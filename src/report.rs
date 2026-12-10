//! The subset of the engine's report that the checks read.
//!
//! Every field is optional or defaulted, so a report with a missing
//! section still parses: a check that lacks its inputs is skipped,
//! never fired on missing data.

use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Report {
    pub payload: Payload,
    pub edge: Edge,
    pub anomaly: Anomaly,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Payload {
    pub hardware: Hardware,
    pub os: Os,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Hardware {
    pub max_touch_points: Option<u32>,
    pub screen_resolution: Option<[u32; 2]>,
    pub available_screen_resolution: Option<[u32; 2]>,
    pub webgl: Gpu,
    pub webgpu: Gpu,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Gpu {
    pub supported: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Os {
    pub platform: Option<String>,
    pub user_agent: Option<String>,
    pub user_agent_data: UaData,
    /// IANA name from Intl, e.g. "Africa/Nairobi".
    pub timezone: Option<String>,
    /// JS `Date#getTimezoneOffset()`: minutes, UTC minus local.
    /// Nairobi (UTC+3) reports -180; Iowa in winter (UTC-6) reports 360.
    pub timezone_offset: Option<i32>,
    pub languages: Option<Vec<String>>,
    pub speech_synthesis: Speech,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UaData {
    pub available: Option<bool>,
    pub mobile: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Speech {
    pub available: Option<bool>,
    pub voice_count: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Edge {
    pub asn: Option<u32>,
    pub as_organization: Option<String>,
    pub asn_bad: Option<bool>,
    pub country: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Anomaly {
    pub risk_score: Option<u32>,
    pub reasons: Vec<String>,
}
