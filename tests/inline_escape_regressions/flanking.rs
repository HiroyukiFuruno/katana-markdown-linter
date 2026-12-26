use super::*;

#[test]
fn md049_keeps_underscore_delimiters_inside_ascii_and_unicode_words_literal() {
    for source in ["*ok* 日本_foo_語", "*ok* a_b_"] {
        let diagnostics = EmphasisStyleRule.evaluate_context(&context(source), None);
        assert!(diagnostics.is_empty(), "{source:?}: {diagnostics:?}");
    }
}

#[test]
fn md050_keeps_double_underscore_delimiters_inside_ascii_and_unicode_words_literal() {
    for source in ["**ok** 日本__foo__語", "**ok** a__b__"] {
        let diagnostics = StrongStyleRule.evaluate_context(&context(source), None);
        assert!(diagnostics.is_empty(), "{source:?}: {diagnostics:?}");
    }
}

#[test]
fn underscore_open_and_close_delimiters_require_their_own_flanking_side() {
    for source in ["*ok* a_foo_!", "*ok* _foo_a"] {
        assert!(EmphasisStyleRule
            .evaluate_context(&context(source), None)
            .is_empty());
    }

    for source in ["**ok** a__foo__!", "**ok** __foo_a"] {
        assert!(StrongStyleRule
            .evaluate_context(&context(source), None)
            .is_empty());
    }
}

#[test]
fn emphasis_and_strong_flanking_accept_commonmark_whitespace_and_punctuation() {
    for source in [
        "*ok* _valid_",
        "*ok*\t_valid_\t",
        "*ok*\u{000C}_valid_\u{000C}",
        "*ok*　_日本語_　",
        "*ok* 。_valid_。",
        "*ok* €_valid_€",
        "*ok* 「_valid_」",
        "*ok* 🧪_valid_🧪",
    ] {
        let diagnostics = EmphasisStyleRule.evaluate_context(&context(source), None);
        assert_eq!(diagnostics.len(), 1, "{source:?}: {diagnostics:?}");
    }

    for source in [
        "**ok** __valid__",
        "**ok**\t__valid__\t",
        "**ok**\u{000C}__valid__\u{000C}",
        "**ok**　__日本語__　",
        "**ok** 。__valid__。",
        "**ok** €__valid__€",
        "**ok** 「__valid__」",
        "**ok** 🧪__valid__🧪",
    ] {
        let diagnostics = StrongStyleRule.evaluate_context(&context(source), None);
        assert_eq!(diagnostics.len(), 1, "{source:?}: {diagnostics:?}");
    }
}

#[test]
fn commonmark_non_space_controls_do_not_enable_underscore_emphasis() {
    for separator in ["\u{000B}", "\u{0085}", "\u{2028}", "\u{2029}"] {
        let source = format!("*ok*{separator}_foo_{separator}");
        let diagnostics = EmphasisStyleRule.evaluate_context(&context(&source), None);
        assert!(diagnostics.is_empty(), "{source:?}: {diagnostics:?}");
    }
}
