use super::*;
pub(super) fn verify_fixes(
    case: &MatrixCase,
    input: &[u8],
    expected: &[u8],
    options: &katana_markdown_linter::LintOptions,
) {
    let mut library_output = String::from_utf8(input.to_vec()).expect("input should be UTF-8");
    for pass in 1..=3 {
        library_output = MarkdownLinter::fix(&library_output, options)
            .unwrap_or_else(|error| panic!("{} library pass {pass}: {error}", case.id))
            .content;
        assert_eq!(
            library_output.as_bytes(),
            expected,
            "{} library pass {pass} differs from independent answer",
            case.id
        );
    }
    let final_diagnostics = MarkdownLinter::lint(&library_output, options)
        .unwrap_or_else(|error| panic!("{} final library lint: {error}", case.id));
    let actual_counts = final_diagnostics.iter().fold(
        BTreeMap::<String, usize>::new(),
        |mut counts, diagnostic| {
            *counts.entry(diagnostic.rule_id.clone()).or_default() += 1;
            assert_ne!(
                diagnostic.fix.as_ref().map(|fix| fix.safety),
                Some(katana_markdown_linter::FixSafety::Safe),
                "{} must not leave safe fixes after convergence",
                case.id
            );
            counts
        },
    );
    assert_eq!(
        actual_counts, case.remaining_diagnostics,
        "{} final diagnostics differ from the independent matrix expectation",
        case.id
    );
}

pub(super) fn verify_format(
    case: &MatrixCase,
    input: &[u8],
    expected: &[u8],
    options: &katana_markdown_linter::LintOptions,
) {
    let layout_options = MarkdownFormatter::layout_lint_options_from(options);
    let mut formatted = String::from_utf8(input.to_vec()).expect("input should be UTF-8");
    for pass in 1..=3 {
        formatted = MarkdownFormatter::format_markdown_with_lint_options(
            &formatted,
            &FormatOptions::default(),
            &layout_options,
        )
        .unwrap_or_else(|error| panic!("{} library format pass {pass}: {error}", case.id))
        .content;
        assert_eq!(
            formatted.as_bytes(),
            expected,
            "{} library format pass {pass} differs from independent answer",
            case.id
        );
    }
}
