#[path = "emphasis_semantics_contract/references.rs"]
mod references;
use katana_markdown_linter::{FixSafety, LintOptions, MarkdownLintConfig, MarkdownLinter};
use pulldown_cmark::{Event, Parser, Tag};
use serde_json::json;

#[derive(Debug, PartialEq, Eq)]
enum Meaning {
    Text(String),
    Structure(String),
}

fn meaning(source: &str) -> Vec<Meaning> {
    let mut result = Vec::new();
    for event in Parser::new(source) {
        match event {
            Event::Text(text) => match result.last_mut() {
                Some(Meaning::Text(previous)) => previous.push_str(&text),
                _ => result.push(Meaning::Text(text.into_string())),
            },
            other => result.push(Meaning::Structure(format!("{other:?}"))),
        }
    }
    result
}

#[test]
fn style_fixes_preserve_meaning_across_delimiter_context_combinations() {
    let mut changes = 0;
    for (rule, width) in [("MD049", 1), ("MD050", 2)] {
        for (source_marker, style) in [("*", "underscore"), ("_", "asterisk")] {
            let options = MarkdownLintConfig {
                raw: json!({"default": false, (rule): {"enabled": true, "style": style}}),
            }
            .to_lint_options();
            let delimiter = source_marker.repeat(width);
            changes += check_delimiters(rule, style, &options, &delimiter);
        }
    }
    assert!(changes > 0, "the corpus must exercise real style edits");
}

fn check_delimiters(rule: &str, style: &str, options: &LintOptions, delimiter: &str) -> usize {
    let contexts = ["", "word ", "*", "_", r"\*", r"\\*", "日本語「"];
    let payloads = [
        "word",
        "pre *nested* post",
        "pre _nested_ post",
        "pre **strong** post",
        "`*code*`",
        "[label](https://example.invalid)",
        "<span>text</span>",
    ];
    let mut changes = 0;
    for (prefix, suffix) in contexts
        .into_iter()
        .flat_map(|p| contexts.into_iter().map(move |s| (p, s)))
    {
        for payload in payloads {
            let source = format!("{prefix}{delimiter}{payload}{delimiter}{suffix}\n");
            let fixed =
                MarkdownLinter::fix(&source, options).expect("style fixing should converge");
            assert_eq!(
                meaning(&source),
                meaning(&fixed.content),
                "{rule} {style}: {source:?} -> {:?}",
                fixed.content
            );
            changes += usize::from(fixed.content != source);
            let second = MarkdownLinter::fix(&fixed.content, options)
                .expect("second fixing should converge");
            assert_eq!(fixed.content, second.content);
        }
    }
    changes
}
