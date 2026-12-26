use super::*;

#[test]
fn lsp_rejects_semantically_invalid_configuration_before_offering_edits() {
    use serde_json::json;

    let directory = std::env::temp_dir().join(format!(
        "kml-lsp-invalid-config-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let config = directory.join(".markdownlint.json");
    let uri = format!("file://{}", directory.join("doc.md").display());
    let source = "- Parent\n    - Child\n";
    let requests = [
        (
            "textDocument/codeAction",
            json!({ "context": { "diagnostics": [] } }),
        ),
        ("textDocument/formatting", json!({})),
        (
            "textDocument/rangeFormatting",
            json!({
                "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 2, "character": 0 } }
            }),
        ),
    ];
    for invalid in [
        json!({"default": false, "MD007": {"enabled": true, "indent": "four"}}),
        json!({"MD003": {"style": "invalid-style"}}),
        json!({"MD999": true}),
        json!([]),
    ] {
        std::fs::write(&config, invalid.to_string()).unwrap();
        let messages = document_requests(&uri, source, &requests);
        for id in 2..=4 {
            let result = response(&messages, id);
            assert!(result.get("result").is_none(), "{invalid}: {result}");
            assert!(result["error"]["message"]
                .as_str()
                .unwrap()
                .contains("Configuration error"));
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
