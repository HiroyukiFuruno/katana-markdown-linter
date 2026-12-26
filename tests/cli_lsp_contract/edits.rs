use super::*;

#[test]
fn lsp_unicode_positions_apply_cleanly_to_the_original_document() {
    use serde_json::json;

    let uri = "file:///workspace/unicode-positions.md";
    let source = "本文\r\n日本語😀 [ text ](https://example.com)\r\n";
    let messages = document_requests(
        uri,
        source,
        &[(
            "textDocument/codeAction",
            json!({ "context": { "diagnostics": [] } }),
        )],
    );
    assert_eq!(
        response(&messages, 1)["result"]["capabilities"]["positionEncoding"],
        "utf-16"
    );
    let action = response(&messages, 2)["result"]
        .as_array()
        .unwrap()
        .iter()
        .find(|action| action["title"] == "Apply MD039 fix")
        .expect("MD039 quickfix");
    let edit = &action["edit"]["changes"][uri][0];
    assert_eq!(
        edit["range"],
        json!({
            "start": { "line": 1, "character": 7 },
            "end": { "line": 1, "character": 13 }
        })
    );
    assert_eq!(
        apply_client_edit(source, edit),
        "本文\r\n日本語😀 [text](https://example.com)\r\n"
    );
    let published = messages
        .iter()
        .find(|message| message["method"] == "textDocument/publishDiagnostics")
        .unwrap();
    let diagnostic = published["params"]["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|diagnostic| diagnostic["code"] == "MD039")
        .unwrap();
    assert_eq!(diagnostic, &action["diagnostics"][0]);
    assert_eq!(
        diagnostic["range"]["start"],
        json!({"line": 1, "character": 6})
    );

    for (source, end_line) in [("😀", 0), ("本文\r\n😀", 1)] {
        let messages = document_requests(uri, source, &[("textDocument/formatting", json!({}))]);
        let edit = &response(&messages, 2)["result"][0];
        assert_eq!(
            edit["range"]["end"],
            json!({ "line": end_line, "character": 2 })
        );
        assert_eq!(
            apply_client_edit(source, edit),
            format!("{}\n", source.replace("\r\n", "\n"))
        );
    }
}

#[test]
fn lsp_range_formatting_keeps_context_and_leaves_unselected_bytes_intact() {
    use serde_json::json;

    let uri = "file:///workspace/format-selection.md";
    for (source, start, end, end_column, expected) in [
        (
            "```text\nalpha\n\n\nbeta\n```\n",
            1,
            5,
            0,
            "```text\nalpha\n\n\nbeta\n```\n",
        ),
        (
            "本文\r\n\r\n- Parent\n    - Child\n\nAfter\r\n",
            3,
            4,
            0,
            "本文\r\n\r\n- Parent\n  - Child\n\nAfter\r\n",
        ),
        (
            "before\n# Heading\nafter\n",
            1,
            2,
            0,
            "before\n\n# Heading\n\nafter\n",
        ),
        ("前\r\n\r\n😀", 2, 2, 2, "前\r\n\r\n😀\n"),
        ("前\r\r😀", 2, 2, 2, "前\r\r😀\n"),
    ] {
        let messages = document_requests(
            uri,
            source,
            &[(
                "textDocument/rangeFormatting",
                json!({
                    "range": { "start": { "line": start, "character": 0 }, "end": { "line": end, "character": end_column } }
                }),
            )],
        );
        let edits = response(&messages, 2)["result"].as_array().unwrap();
        if expected == source {
            assert!(edits.is_empty(), "{edits:?}");
        } else {
            assert_eq!(edits.len(), 1, "{source:?}");
            assert_eq!(apply_client_edit(source, &edits[0]), expected);
        }
    }
}
