use crate::{LintOptions, MarkdownLinter};

#[test]
fn ignores_indented_lines_inside_fenced_diagrams() {
    let content = "# Title\n\n```mermaid\ngraph TD\n    A --> B\n```\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");

    assert!(results.iter().all(|result| result.rule_id != "MD046"));
}

#[test]
fn ignores_indented_list_items_as_code_block() {
    let content = "```rust\nlet x = 1;\n```\n\n- item\n    - nested\n    - nested2\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");

    assert!(results.iter().all(|result| result.rule_id != "MD046"));
}

#[test]
fn emits_per_block_diagnostic_with_fix() {
    let content = "```rust\nlet x = 1;\n```\n\n    indented code\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");
    let md046: Vec<_> = results.iter().filter(|r| r.rule_id == "MD046").collect();

    assert_eq!(md046.len(), 1);
    assert!(md046[0].fix.is_some(), "should have a fix");
}

#[test]
fn fix_converts_indented_block_to_fenced() {
    let content = "```rust\nlet x = 1;\n```\n\n    hello\n    world\n";
    let result = MarkdownLinter::fix(content, &LintOptions::default()).expect("fix runs");

    assert!(result.content.contains("hello\nworld\n```"));
    assert!(!result.content.contains("    hello"));
    assert!(result.applied_fixes >= 1);
}

#[test]
fn two_separate_indented_blocks_produce_two_diagnostics() {
    let content = "```rust\nfn x() {}\n```\n\n    block one\n\n    block two\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");
    let md046: Vec<_> = results.iter().filter(|r| r.rule_id == "MD046").collect();

    assert_eq!(md046.len(), 2);
    assert!(md046[0].fix.is_some());
    assert!(md046[1].fix.is_some());
}

#[test]
fn pure_indented_only_document_emits_no_diagnostic() {
    let content = "    only indented\n    no fenced blocks\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");

    assert!(results.iter().all(|r| r.rule_id != "MD046"));
}
