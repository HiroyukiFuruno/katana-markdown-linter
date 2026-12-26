use super::*;

#[test]
fn lsp_re_diagnoses_on_watched_config_change() {
    let temp_dir = std::env::temp_dir().join(format!(
        "kml-test-workspace-watch-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let config_path = temp_dir.join(".markdownlint.json");
    // Initially enable MD018 (default)
    std::fs::write(&config_path, r#"{ "MD018": true }"#).unwrap();

    let md_path = temp_dir.join("bad.md");
    let md_uri = format!("file://{}", md_path.to_str().unwrap());
    let config_uri = format!("file://{}", config_path.to_str().unwrap());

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
        // Change config to disable MD018
        {
            std::fs::write(&config_path, r#"{ "MD018": false }"#).unwrap();
            frame(notification(
                "workspace/didChangeWatchedFiles",
                serde_json::json!({
                    "changes": [
                        { "uri": config_uri, "type": 2 } // Changed
                    ]
                }),
            ))
        },
        frame(request(2, "shutdown", serde_json::json!(null))),
        frame(notification("exit", serde_json::json!(null))),
    ]
    .join("");

    let output = run_lsp(&input);
    assert!(output.status.success());
    let messages = decode_messages(&output.stdout);

    let diagnostics_notifications: Vec<_> = messages
        .iter()
        .filter(|message| message["method"] == "textDocument/publishDiagnostics")
        .collect();

    // Should have 2 diagnostics notifications: one from didOpen, one from watched files change
    assert!(diagnostics_notifications.len() >= 2);

    let last_diagnostics = diagnostics_notifications.last().unwrap();
    let diagnostic_codes = last_diagnostics["params"]["diagnostics"]
        .as_array()
        .expect("diagnostics should be an array")
        .iter()
        .map(|diagnostic| diagnostic["code"].as_str().unwrap())
        .collect::<Vec<_>>();

    assert!(
        !diagnostic_codes.contains(&"MD018"),
        "MD018 should be disabled after watched file change, but found in {:?}",
        diagnostic_codes
    );

    let _ = std::fs::remove_dir_all(temp_dir);
}

#[test]
fn lsp_config_rule_options_reflect_in_diagnostics_and_quick_fixes() {
    let temp_dir = std::env::temp_dir().join(format!(
        "kml-test-workspace-options-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&temp_dir).unwrap();

    let config_path = temp_dir.join(".markdownlint.json");
    // Configure MD049 (emphasis-style) to 'underscore'
    std::fs::write(&config_path, r#"{ "MD049": { "style": "underscore" } }"#).unwrap();

    let md_path = temp_dir.join("style.md");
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
                    "text": "*Asterisk emphasis*\n"
                }
            }),
        )),
        frame(request(
            2,
            "textDocument/codeAction",
            serde_json::json!({
                "textDocument": { "uri": md_uri },
                "range": {
                    "start": { "line": 0, "character": 0 },
                    "end": { "line": 0, "character": 1 }
                },
                "context": { "diagnostics": [] }
            }),
        )),
        frame(request(3, "shutdown", serde_json::json!(null))),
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

    let md049_diagnostic = diagnostics["params"]["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["code"] == "MD049")
        .expect("MD049 diagnostic should be present for asterisk when underscore is configured");

    assert!(md049_diagnostic["message"]
        .as_str()
        .unwrap()
        .contains("Emphasis style"));

    let code_actions = response(&messages, 2);
    let md049_action = code_actions["result"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["title"].as_str().unwrap().contains("MD049"))
        .expect("MD049 quick fix should be present");

    let changes = &md049_action["edit"]["changes"][&md_uri];
    assert_eq!(changes[0]["newText"], "_Asterisk emphasis_");

    let _ = std::fs::remove_dir_all(temp_dir);
}
