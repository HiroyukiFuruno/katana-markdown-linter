use super::*;

#[test]
fn formatter_normalizes_line_endings_and_final_newline() {
    let formatted =
        MarkdownFormatter::format_markdown("# Title\r\nText\r", &FormatOptions::default())
            .expect("format should succeed");

    assert_eq!(formatted.content, "# Title\n\nText\n");
    assert!(formatted.applied_operations >= 2);
}

#[test]
fn formatter_applies_layout_subset_without_semantic_style_rewrites() {
    let source = "# Title\nText\n\n\n## Next\n```rust\ncode\n```\n| A | B |\n|---|---|\n| 1 | 2 |";
    let formatted = MarkdownFormatter::format_markdown(source, &FormatOptions::default())
        .expect("format should succeed");

    assert_eq!(
        formatted.content,
        "# Title\n\nText\n\n## Next\n\n```rust\ncode\n```\n\n| A | B |\n|---|---|\n| 1 | 2 |\n"
    );
}

#[test]
fn formatter_is_idempotent() {
    let source = "# Title\nText\n\n\n-  item\n";
    let first = MarkdownFormatter::format_markdown(source, &FormatOptions::default())
        .expect("first format should succeed");
    let second = MarkdownFormatter::format_markdown(&first.content, &FormatOptions::default())
        .expect("second format should succeed");

    assert_eq!(first.content, second.content);
    assert_eq!(second.applied_operations, 0);
}

#[test]
fn formatter_does_not_remove_trailing_spaces() {
    let formatted =
        MarkdownFormatter::format_markdown("hard break  \nnext\n", &FormatOptions::default())
            .expect("format should succeed");

    assert_eq!(formatted.content, "hard break  \nnext\n");
}

#[test]
fn formatter_reduces_trailing_blank_lines_to_single_final_newline() {
    let formatted = MarkdownFormatter::format_markdown("Text\n\n\n", &FormatOptions::default())
        .expect("format should succeed");

    assert_eq!(formatted.content, "Text\n");
}
