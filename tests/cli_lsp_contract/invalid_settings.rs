use super::*;

#[test]
fn lsp_formatting_returns_error_on_malformed_config() {
    let temp_dir = std::env::temp_dir().join(format!(
        "kml-test-workspace-fmt-error-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let config_path = temp_dir.join(".markdownlint.json");
    std::fs::write(&config_path, r#"{ "MD018": "#).unwrap(); // Malformed

    let md_path = temp_dir.join("bad.md");
    let md_uri = format!("file://{}", md_path.to_str().unwrap());

    let input = [
        frame(request(
            1,
            "initialize",
            serde_json::json!({ "capabilities": {} }),
        )),
        frame(notification(
            "textDocument/didOpen",
            serde_json::json!({
                "textDocument": {
                    "uri": md_uri,
                    "languageId": "markdown",
                    "version": 1,
                    "text": "#Title\n"
                }
            }),
        )),
        frame(request(
            2,
            "textDocument/formatting",
            serde_json::json!({
                "textDocument": { "uri": md_uri },
                "options": { "tabSize": 2, "insertSpaces": true }
            }),
        )),
        frame(request(3, "shutdown", serde_json::json!(null))),
        frame(notification("exit", serde_json::json!(null))),
    ]
    .join("");

    let output = run_lsp(&input);
    assert!(output.status.success());
    let messages = decode_messages(&output.stdout);

    let formatting_response = response(&messages, 2);
    assert!(formatting_response.get("error").is_some());
    assert!(formatting_response["error"]["message"]
        .as_str()
        .unwrap()
        .contains("Configuration error"));

    let _ = std::fs::remove_dir_all(temp_dir);
}

#[test]
fn lsp_handles_malformed_config() {
    let temp_dir = std::env::temp_dir().join(format!(
        "kml-test-workspace-malformed-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let config_path = temp_dir.join(".markdownlint.json");
    std::fs::write(&config_path, r#"{ "MD018": "#).unwrap(); // Malformed JSON

    let md_path = temp_dir.join("bad.md");
    let md_uri = format!("file://{}", md_path.to_str().unwrap());

    let input = [
        frame(request(
            1,
            "initialize",
            serde_json::json!({ "capabilities": {} }),
        )),
        frame(notification(
            "textDocument/didOpen",
            serde_json::json!({
                "textDocument": {
                    "uri": md_uri,
                    "languageId": "markdown",
                    "version": 1,
                    "text": "#Title\n"
                }
            }),
        )),
        frame(request(2, "shutdown", serde_json::json!(null))),
        frame(notification("exit", serde_json::json!(null))),
    ]
    .join("");

    let output = run_lsp(&input);
    // It should not crash (status success)
    assert!(output.status.success());
    let messages = decode_messages(&output.stdout);

    // Should receive window/showMessage notification for the error
    let show_message = messages
        .iter()
        .find(|message| message["method"] == "window/showMessage")
        .expect("window/showMessage notification should be sent for malformed config");
    assert_eq!(show_message["params"]["type"], 1); // Error
    assert!(show_message["params"]["message"]
        .as_str()
        .unwrap()
        .contains("Configuration error"));

    let diagnostics = messages
        .iter()
        .find(|message| message["method"] == "textDocument/publishDiagnostics")
        .expect("diagnostics notification should be sent");

    let diagnostic_codes = diagnostics["params"]["diagnostics"]
        .as_array()
        .expect("diagnostics should be an array")
        .iter()
        .map(|diagnostic| diagnostic["code"].as_str().unwrap())
        .collect::<Vec<_>>();

    // Should NOT fallback to default. It should report config-error and NO MD018.
    assert!(
        diagnostic_codes.contains(&"config-error"),
        "config-error diagnostic should be present, but found in {:?}",
        diagnostic_codes
    );
    assert!(
        !diagnostic_codes.contains(&"MD018"),
        "MD018 should NOT be present when config is malformed, but found in {:?}",
        diagnostic_codes
    );

    let _ = std::fs::remove_dir_all(temp_dir);
}
