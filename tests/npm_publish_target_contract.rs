use serde_json::{json, Value};
use std::process::{Command, Output};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn evaluate(status: i32, stdout: &str, stderr: &str) -> Output {
    let result = json!({ "status": status, "stdout": stdout, "stderr": stderr });
    Command::new("node")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-e", r#"
            const { NpmPublishTargetVerifier } = require("./scripts/release/verify-npm-publish-target.js");
            new NpmPublishTargetVerifier("wrappers/npm").verifyPublishable(JSON.parse(process.argv[1]));
        "#])
        .arg(result.to_string())
        .output()
        .expect("node must run the npm response validator")
}

fn error_payload(code: &str, summary: &str) -> Value {
    json!({"error": {"code": code, "summary": summary}})
}

#[test]
fn npm_publish_target_accepts_missing_version() {
    let message = format!("No match found for version {VERSION}");
    let response = error_payload("E404", &message);
    let output = evaluate(1, &response.to_string(), "npm error code E404");
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn npm_publish_target_rejects_existing_version() {
    let output = evaluate(0, &json!(VERSION).to_string(), "");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("is already published on npm"));
}

#[test]
fn npm_publish_target_accepts_unpublished_version_window() {
    let response = error_payload("E404", "Unpublished on 2026-05-01T03:48:41.592Z");
    let output = evaluate(1, &response.to_string(), "");
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr)
        .contains("is not published yet but is reported as Unpublished on npm"));
}

#[test]
fn npm_publish_target_rejects_unknown_registry_failure() {
    for (status, response) in [
        (1, error_payload("EAI_AGAIN", "network timeout")),
        (1, error_payload("E404", "No match found for version 0.0.0")),
        (1, error_payload("E404", "Registry route missing")),
        (2, error_payload("E404", "Unpublished on 2026-05-01")),
        (0, Value::Null),
    ] {
        let output = evaluate(status, &response.to_string(), "Unpublished on npm / E404");
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("Could not verify npm publish target")
        );
    }
}

#[test]
fn npm_publish_target_rejects_invalid_json() {
    for stdout in ["", "{", "not found"] {
        let output = evaluate(1, stdout, "npm ERR! 404 Not Found");
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("SyntaxError"));
    }
}
