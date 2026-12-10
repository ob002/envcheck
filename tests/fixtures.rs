use envcheck::{evaluate, report::Report, rescore, solar_offset_min, ALERT_THRESHOLD};

fn load(name: &str) -> Report {
    let path = format!("{}/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn codes(r: &Report) -> Vec<&'static str> {
    evaluate(r).into_iter().map(|f| f.code).collect()
}

#[test]
fn captured_agent_session_was_below_threshold() {
    let r = load("agent_gcp_playground.json");
    let score = r.anomaly.risk_score.unwrap();
    assert_eq!(score, 55);
    assert!(score < ALERT_THRESHOLD);
}

#[test]
fn captured_agent_session_fires_every_check() {
    let r = load("agent_gcp_playground.json");
    assert_eq!(
        codes(&r),
        vec![
            "NET_HOSTING_ASN",
            "UA_DECLARED_AUTOMATION",
            "TZ_GEO_MISMATCH",
            "DESKTOP_NO_RENDER_STACK",
        ]
    );
}

#[test]
fn captured_agent_session_crosses_threshold_with_checks() {
    let r = load("agent_gcp_playground.json");
    let (before, after) = rescore(&r, &evaluate(&r));
    assert_eq!(before, 55);
    assert!(after >= ALERT_THRESHOLD, "after={after}");
}

#[test]
fn agent_crosses_threshold_even_without_the_ua_token() {
    // A careful operator strips "Claude-Agent" from the UA. The environment
    // checks alone must still push it over the line.
    let mut r = load("agent_gcp_playground.json");
    r.payload.os.user_agent = Some(
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36".into(),
    );
    let f = evaluate(&r);
    assert!(!f.iter().any(|x| x.code == "UA_DECLARED_AUTOMATION"));
    let (_, after) = rescore(&r, &f);
    assert!(after >= ALERT_THRESHOLD, "after={after}");
}

#[test]
fn real_human_brave_linux_session_is_silent() {
    // Real laptop: empty timezone name, empty languages, avail == full screen,
    // no WebGPU, no voices. None of that may fire.
    let r = load("human_brave_linux_real.json");
    assert!(codes(&r).is_empty(), "{:?}", codes(&r));
}

#[test]
fn real_human_session_stays_silent_even_without_touch() {
    // Same real machine treated as a plain desktop (no touchscreen): WebGL is
    // present, so the render-stack check must still stay quiet.
    let mut r = load("human_brave_linux_real.json");
    r.payload.hardware.max_touch_points = Some(0);
    assert!(codes(&r).is_empty(), "{:?}", codes(&r));
}

#[test]
fn synthetic_windows_human_session_is_silent() {
    let r = load("human_nairobi_synthetic.json");
    assert!(codes(&r).is_empty(), "{:?}", codes(&r));
}

#[test]
fn solar_offsets_match_js_sign_convention() {
    assert_eq!(solar_offset_min(36.8219), -147); // Nairobi, real tz -180
    assert_eq!(solar_offset_min(-95.8517), 383); // Iowa, real tz 360
    assert_eq!(solar_offset_min(0.0), 0);
}

#[test]
fn far_off_solar_zones_stay_quiet() {
    // Kashgar, China: clock on Beijing time (UTC+8, offset -480) while solar
    // time is ~UTC+5. One of the largest legal gaps on Earth.
    let mut r = load("human_nairobi_synthetic.json");
    r.payload.os.timezone_offset = Some(-480);
    r.edge.longitude = Some(75.99);
    assert!(!codes(&r).contains(&"TZ_GEO_MISMATCH"));
}

#[test]
fn already_flagged_asn_is_not_double_counted() {
    let mut r = load("agent_gcp_playground.json");
    r.edge.asn_bad = Some(true);
    assert!(!codes(&r).contains(&"NET_HOSTING_ASN"));
}

#[test]
fn mobile_is_never_treated_as_gpu_less_desktop() {
    let mut r = load("agent_gcp_playground.json");
    r.payload.os.platform = Some("Linux armv8l".into());
    r.payload.hardware.max_touch_points = Some(5);
    assert!(!codes(&r).contains(&"DESKTOP_NO_RENDER_STACK"));
}

#[test]
fn missing_fields_skip_checks_instead_of_firing() {
    let r: Report = serde_json::from_str("{}").unwrap();
    assert!(evaluate(&r).is_empty());
}
