use super::*;

#[test]
fn md050_preserves_outer_emphasis_when_styling_triple_strong_delimiters() {
    let source = "***hello***\n";
    let fixed = MarkdownLinter::fix(source, &options_with_styles(&[("MD050", "underscore")]))
        .expect("fix should run");

    assert_eq!(fixed.content, "*__hello__*\n");
}

#[test]
fn both_style_rules_keep_nested_emphasis_meaning_for_triple_delimiters() {
    let source = "***hello***\n";
    let fixed = MarkdownLinter::fix(
        source,
        &options_with_styles(&[("MD049", "underscore"), ("MD050", "underscore")]),
    )
    .expect("fix should run");

    assert_eq!(fixed.content, "___hello___\n");
}

#[test]
fn md050_uses_nested_parser_event_for_strong_inside_emphasis() {
    let source = "**outer *inner* text**\n";
    let fixed = MarkdownLinter::fix(source, &options_with_styles(&[("MD050", "underscore")]))
        .expect("fix should run");

    assert_eq!(fixed.content, "__outer *inner* text__\n");
}

#[test]
fn crossing_emphasis_candidate_keeps_diagnostic_without_semantics_changing_fix() {
    let source = "*foo _bar* baz_";
    let options = RuleConfig {
        enabled: true,
        properties: [("style".to_owned(), "underscore".to_owned())]
            .into_iter()
            .collect(),
    };
    let diagnostics = EmphasisStyleRule.evaluate_configured(
        Path::new("inline-escape.md"),
        source,
        Some(&options),
    );

    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0].fix_info.is_none());
}

#[test]
fn nested_emphasis_style_change_preserves_parser_structure_and_text() {
    let source = include_str!("../fixtures/document-answer-fix/original/original-064.md");
    let options = RuleConfig {
        enabled: true,
        properties: [("style".to_owned(), "underscore".to_owned())]
            .into_iter()
            .collect(),
    };
    let diagnostics = EmphasisStyleRule.evaluate_configured(
        Path::new("inline-escape.md"),
        source,
        Some(&options),
    );

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0]
            .fix_info
            .as_ref()
            .expect("equivalent nested style should be fixable")
            .replacement,
        "_nested strong_"
    );
    assert_eq!(
        MarkdownLinter::fix(source, &options_with_styles(&[("MD049", "underscore")]))
            .expect("fix should run")
            .content,
        source.replacen("*nested strong*", "_nested strong_", 1)
    );
}

#[test]
fn emphasis_events_do_not_create_candidates_inside_block_literals() {
    let source = "*valid*\n\n    *indented*\n\n<!--\n*html block*\n-->\n";
    let fixed = MarkdownLinter::fix(source, &options_with_styles(&[("MD049", "underscore")]))
        .expect("fix should run");

    assert_eq!(
        fixed.content,
        "_valid_\n\n    *indented*\n\n<!--\n*html block*\n-->\n"
    );
}
