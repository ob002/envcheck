//! Environment contradiction checks.
//!
//! Each check compares two things a report claims about the same visitor
//! (where the IP is vs. what the clock says, "desktop Chrome" vs. no GPU at
//! all) and emits a finding in the engine's own shape:
//! `{ code, domain, weight, detail }`.
//!
//! Checks only fire on data that is present. A missing field skips the
//! check; it never counts as evidence.

pub mod asn;
pub mod report;

use report::Report;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub code: &'static str,
    pub domain: &'static str,
    pub weight: u32,
    pub detail: String,
}

/// Tolerance between the browser clock and the IP's solar time.
/// Real time zones sit up to ~2.5 h off solar time (western China, Spain,
/// Argentina) and DST adds one more, so 3 h keeps honest users quiet.
pub const TZ_TOLERANCE_MIN: i32 = 180;

/// Engine's alert threshold as shown on the playground ("threshold ≥70").
pub const ALERT_THRESHOLD: u32 = 70;

/// Tokens a client uses to announce itself as automated.
const DECLARED_AGENT_TOKENS: &[&str] = &[
    "headlesschrome",
    "bot/",
    "crawler",
    "spider",
    "claude-agent",
    "claude-user",
    "chatgpt-user",
    "gptbot",
    "perplexity",
    "python-requests",
    "playwright",
    "puppeteer",
    "selenium",
    "phantomjs",
];

pub fn evaluate(r: &Report) -> Vec<Finding> {
    let mut out = Vec::new();
    for check in [
        hosting_asn,
        declared_agent_ua,
        tz_geo_mismatch,
        tz_name_missing,
        empty_languages,
        desktop_without_render_stack,
        screen_without_os_chrome,
    ] {
        if let Some(f) = check(r) {
            out.push(f);
        }
    }
    out
}

/// IP sits in a cloud/hosting network but the engine's ASN flag is false.
/// Skipped when the engine already flagged the ASN, so it is never counted
/// twice.
fn hosting_asn(r: &Report) -> Option<Finding> {
    if r.edge.asn_bad == Some(true) {
        return None;
    }
    let provider = asn::hosting_provider(r.edge.asn, r.edge.as_organization.as_deref())?;
    Some(Finding {
        code: "NET_HOSTING_ASN",
        domain: "network",
        weight: 20,
        detail: format!(
            "asn={} org={} provider={}",
            r.edge.asn.map(|a| a.to_string()).unwrap_or_default(),
            r.edge.as_organization.clone().unwrap_or_default(),
            provider
        ),
    })
}

/// The User-Agent string itself says the client is automated.
fn declared_agent_ua(r: &Report) -> Option<Finding> {
    let ua = r.payload.os.user_agent.as_deref()?;
    let lower = ua.to_ascii_lowercase();
    let token = DECLARED_AGENT_TOKENS.iter().find(|t| lower.contains(*t))?;
    Some(Finding {
        code: "UA_DECLARED_AUTOMATION",
        domain: "automation",
        weight: 30,
        detail: format!("token={token}"),
    })
}

/// Expected `getTimezoneOffset()` for a longitude, from solar time.
/// East is positive longitude and negative offset (Nairobi 36.8E -> -147).
pub fn solar_offset_min(longitude: f64) -> i32 {
    (-(longitude / 15.0) * 60.0).round() as i32
}

/// Browser clock and IP location disagree by more than the tolerance.
fn tz_geo_mismatch(r: &Report) -> Option<Finding> {
    let offset = r.payload.os.timezone_offset?;
    let lon = r.edge.longitude?;
    let expected = solar_offset_min(lon);
    let gap = (offset - expected).abs();
    if gap <= TZ_TOLERANCE_MIN {
        return None;
    }
    Some(Finding {
        code: "TZ_GEO_MISMATCH",
        domain: "consistency",
        weight: 15,
        detail: format!(
            "tzOffset={offset}min expectedFromGeo~{expected}min gap={gap}min country={}",
            r.edge.country.clone().unwrap_or_default()
        ),
    })
}

/// Intl reported no IANA zone name. Every shipping browser returns one;
/// an empty value means the field was stripped or the runtime is stubbed.
fn tz_name_missing(r: &Report) -> Option<Finding> {
    match r.payload.os.timezone.as_deref() {
        Some(tz) if tz.trim().is_empty() => Some(Finding {
            code: "TZ_NAME_MISSING",
            domain: "consistency",
            weight: 10,
            detail: "Intl timeZone empty".into(),
        }),
        _ => None,
    }
}

/// `navigator.languages` is an empty list. Browsers always report at least
/// the UI language; only stubbed or headless runtimes return [].
fn empty_languages(r: &Report) -> Option<Finding> {
    match &r.payload.os.languages {
        Some(l) if l.is_empty() => Some(Finding {
            code: "LOCALE_LANGUAGES_EMPTY",
            domain: "consistency",
            weight: 15,
            detail: "navigator.languages=[]".into(),
        }),
        _ => None,
    }
}

fn is_desktop(r: &Report) -> bool {
    let os = &r.payload.os;
    let mobile = os.user_agent_data.mobile == Some(true);
    let touch = r.payload.hardware.max_touch_points.unwrap_or(0) > 0;
    let desktop_platform = os
        .platform
        .as_deref()
        .map(|p| {
            let p = p.to_ascii_lowercase();
            p.contains("linux") || p.contains("win") || p.contains("mac")
        })
        .unwrap_or(false);
    // Android reports "Linux armv8l"; touch points rule it out.
    desktop_platform && !mobile && !touch
}

/// Desktop browser with no WebGL, no WebGPU and no speech voices.
/// Any one of these can be off on a real machine; all three off together is
/// the signature of a headless/VM runtime without a GPU or audio stack.
fn desktop_without_render_stack(r: &Report) -> Option<Finding> {
    if !is_desktop(r) {
        return None;
    }
    let hw = &r.payload.hardware;
    let sp = &r.payload.os.speech_synthesis;
    let no_webgl = hw.webgl.supported == Some(false);
    let no_webgpu = hw.webgpu.supported == Some(false);
    let no_voices = sp.voice_count == Some(0) || sp.available == Some(false);
    if !(no_webgl && no_webgpu && no_voices) {
        return None;
    }
    Some(Finding {
        code: "DESKTOP_NO_RENDER_STACK",
        domain: "vm",
        weight: 20,
        detail: "webgl=false webgpu=false speechVoices=0 on desktop UA".into(),
    })
}

/// Available screen equals full screen on a desktop OS: no taskbar, dock or
/// panel, which is what a bare virtual framebuffer (Xvfb) looks like.
/// Kept low-weight: auto-hidden taskbars do this on real machines too.
fn screen_without_os_chrome(r: &Report) -> Option<Finding> {
    if !is_desktop(r) {
        return None;
    }
    let full = r.payload.hardware.screen_resolution?;
    let avail = r.payload.hardware.available_screen_resolution?;
    if full != avail {
        return None;
    }
    Some(Finding {
        code: "SCREEN_NO_OS_CHROME",
        domain: "vm",
        weight: 5,
        detail: format!(
            "screen={}x{} avail={}x{}",
            full[0], full[1], avail[0], avail[1]
        ),
    })
}

/// Engine score plus new findings, clamped to 100 like the engine.
pub fn rescore(r: &Report, findings: &[Finding]) -> (u32, u32) {
    let base = r.anomaly.risk_score.unwrap_or(0);
    let added: u32 = findings.iter().map(|f| f.weight).sum();
    (base, (base + added).min(100))
}
