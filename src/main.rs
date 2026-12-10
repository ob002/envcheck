use std::{env, fs, process::ExitCode};

use envcheck::{evaluate, report::Report, rescore, ALERT_THRESHOLD};

fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: envcheck <report.json>");
        return ExitCode::from(2);
    };
    let raw = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("read {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let report: Report = match serde_json::from_str(&raw) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("parse {path}: {e}");
            return ExitCode::from(2);
        }
    };

    let findings = evaluate(&report);
    let (before, after) = rescore(&report, &findings);

    let out = serde_json::json!({
        "engineRiskScore": before,
        "engineReasons": report.anomaly.reasons,
        "newFindings": findings,
        "riskScoreWithChecks": after,
        "threshold": ALERT_THRESHOLD,
        "alertBefore": before >= ALERT_THRESHOLD,
        "alertAfter": after >= ALERT_THRESHOLD,
    });
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
    ExitCode::SUCCESS
}
