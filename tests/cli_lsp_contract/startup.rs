use super::*;

#[test]
fn lsp_initialize_reports_diagnostics_and_formats_open_document() {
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
                    "uri": "file:///workspace/bad.md",
                    "languageId": "markdown",
                    "version": 1,
                    "text": "#Title\r\nText\n\n\n"
                }
            }),
        )),
        frame(request(
            2,
            "textDocument/formatting",
            serde_json::json!({
                "textDocument": { "uri": "file:///workspace/bad.md" },
                "options": { "tabSize": 2, "insertSpaces": true }
            }),
        )),
        frame(request(
            3,
            "textDocument/rangeFormatting",
            serde_json::json!({
                "textDocument": { "uri": "file:///workspace/bad.md" },
                "range": {
                    "start": { "line": 1, "character": 0 },
                    "end": { "line": 4, "character": 0 }
                },
                "options": { "tabSize": 2, "insertSpaces": true }
            }),
        )),
        frame(request(
            4,
            "textDocument/codeAction",
            serde_json::json!({
                "textDocument": { "uri": "file:///workspace/bad.md" },
                "range": {
                    "start": { "line": 0, "character": 0 },
                    "end": { "line": 0, "character": 6 }
                },
                "context": { "diagnostics": [] }
            }),
        )),
        frame(request(5, "shutdown", serde_json::json!(null))),
        frame(notification("exit", serde_json::json!(null))),
    ]
    .join("");

    let output = run_lsp(&input);
    assert!(output.status.success());
    let messages = decode_messages(&output.stdout);

    let initialize = response(&messages, 1);
    assert_eq!(
        initialize["result"]["serverInfo"]["name"],
        "katana-markdown-linter"
    );
    assert_eq!(
        initialize["result"]["capabilities"]["documentFormattingProvider"],
        true
    );

    let diagnostics = messages
        .iter()
        .find(|message| message["method"] == "textDocument/publishDiagnostics")
        .expect("diagnostics notification should be sent");
    let diagnostic_codes = diagnostics["params"]["diagnostics"]
        .as_array()
        .expect("diagnostics should be an array")
        .iter()
        .map(|diagnostic| diagnostic["code"].clone())
        .collect::<Vec<_>>();
    assert!(diagnostic_codes.contains(&Value::String("MD018".to_string())));

    let formatting = response(&messages, 2);
    assert_eq!(formatting["result"][0]["newText"], "#Title\nText\n");

    let range_formatting = response(&messages, 3);
    assert_eq!(range_formatting["result"][0]["range"]["start"]["line"], 1);
    assert_eq!(range_formatting["result"][0]["range"]["end"]["line"], 4);
    assert_eq!(range_formatting["result"][0]["newText"], "Text\n");

    let code_actions = response(&messages, 4);
    assert_eq!(code_actions["result"][0]["kind"], "quickfix");
    assert!(code_actions["result"][0]["edit"]["changes"]
        .get("file:///workspace/bad.md")
        .is_some());
    assert_eq!(response(&messages, 5)["result"], Value::Null);
}
