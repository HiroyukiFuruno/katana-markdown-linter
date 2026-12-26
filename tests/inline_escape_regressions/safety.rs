use super::*;

#[test]
fn closed_delimiter_frames_preserve_meaning_across_public_fix_inputs() {
    let cases = [
        (
            "MD049",
            "underscore",
            "before *emphasis* after",
            "before _emphasis_ after",
        ),
        (
            "MD049",
            "underscore",
            "日本語「*強調*」終端",
            "日本語「_強調_」終端",
        ),
        (
            "MD049",
            "asterisk",
            "[label](https://example.invalid) _emphasis_ <span>literal</span>",
            "[label](https://example.invalid) *emphasis* <span>literal</span>",
        ),
        (
            "MD049",
            "underscore",
            r"before \*literal\* and *emphasis* after",
            r"before \*literal\* and _emphasis_ after",
        ),
        (
            "MD050",
            "underscore",
            "before **strong** after",
            "before __strong__ after",
        ),
        (
            "MD050",
            "underscore",
            "前（**強調**）後",
            "前（__強調__）後",
        ),
        (
            "MD050",
            "asterisk",
            "prefix __strong__ suffix",
            "prefix **strong** suffix",
        ),
    ];

    for (rule, style, source, expected) in cases {
        let fixed = MarkdownLinter::fix(source, &options_with_styles(&[(rule, style)]))
            .expect("fix should run");
        assert_eq!(fixed.content, expected, "{rule} {source:?}");
    }
}

#[test]
fn target_underscore_that_cannot_open_in_word_context_has_no_safe_fix() {
    let source = "foo*bar*";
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
fn inline_link_precedence_suppresses_false_emphasis_candidate() {
    let source = "*[foo*](bar)";
    let diagnostics = EmphasisStyleRule.evaluate(Path::new("inline-escape.md"), source);

    assert!(diagnostics.is_empty());
}

#[test]
fn emphasis_style_ranges_are_unicode_safe_and_crlf_independent() {
    let source = "日本語 *valid*\r\n次の行 *valid*\r\n";
    let diagnostics = EmphasisStyleRule.evaluate_context(&context(source), None);

    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn emphasis_scanners_preserve_code_delimiter_protection() {
    let source = "`*literal* and **literal**` _valid_ __valid__\n";
    assert!(EmphasisStyleRule
        .evaluate_context(&context(source), None)
        .is_empty());
    assert!(StrongStyleRule
        .evaluate_context(&context(source), None)
        .is_empty());
}
