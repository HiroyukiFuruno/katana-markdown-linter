use super::*;

#[test]
fn lsp_respects_workspace_config() {
    let temp_dir = std::env::temp_dir().join(format!(
        "kml-test-workspace-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let config_path = temp_dir.join(".markdownlint.json");
    std::fs::write(&config_path, r#"{ "MD018": false }"#).unwrap();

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
    assert!(output.status.success());
    let messages = decode_messages(&output.stdout);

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

    // MD018 (no-atx-spacing) should be disabled by config
    assert!(
        !diagnostic_codes.contains(&"MD018"),
        "MD018 should be disabled by config, but found in {:?}",
        diagnostic_codes
    );

    let _ = std::fs::remove_dir_all(temp_dir);
}

#[test]
fn lsp_respects_jsonc_config() {
    let temp_dir = std::env::temp_dir().join(format!(
        "kml-test-workspace-jsonc-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let config_path = temp_dir.join(".markdownlint.jsonc");
    // JSONC with comments
    std::fs::write(
        &config_path,
        r#"{
        // Disable MD018
        "MD018": false
    }"#,
    )
    .unwrap();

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
    assert!(output.status.success());
    let messages = decode_messages(&output.stdout);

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

    assert!(
        !diagnostic_codes.contains(&"MD018"),
        "MD018 should be disabled by jsonc config, but found in {:?}",
        diagnostic_codes
    );

    let _ = std::fs::remove_dir_all(temp_dir);
}
