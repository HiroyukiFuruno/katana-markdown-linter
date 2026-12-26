use super::localized::LocalizedCliReport;
use super::render::render_text_report;
use super::*;
use crate::cli::args::Cli;
use crate::i18n::Locale;
use crate::{LintResult, Severity};
use std::path::Path;

fn diagnostic_report(path: &str, unsafe_fix: bool) -> CliReport {
    let mut report = CliReport {
        command: "check",
        summary: CliSummary::default(),
        files: vec![FileReport {
            path: path.into(),
            diagnostics: vec![heading_diagnostic(unsafe_fix)],
            applied_fixes: 0,
            fix_details: Vec::new(),
            changed: false,
        }],
        errors: Vec::new(),
    };
    report.recompute_summary();
    report
}

fn heading_diagnostic(unsafe_fix: bool) -> LintResult {
    const HEADING_END_COLUMN: usize = 6;
    let message = "No space after hash on atx style heading";
    LintResult {
        rule_id: "MD018".into(),
        rule_name: "no-missing-space-atx".into(),
        message: message.into(),
        message_id: "rule.generic".into(),
        message_params: crate::i18n::MessageCatalog::diagnostic_message_params(
            "MD018",
            "no-missing-space-atx",
            message,
        ),
        severity: Severity::Warning,
        line: 1,
        column: 1,
        end_line: 1,
        end_column: HEADING_END_COLUMN,
        fix: unsafe_fix.then(|| crate::Fix {
            range: crate::Range {
                start_line: 1,
                start_column: 1,
                end_line: 1,
                end_column: HEADING_END_COLUMN,
            },
            replacement: "# Heading".into(),
            safety: crate::FixSafety::Unsafe,
        }),
    }
}

#[test]
fn renders_text_report_contract_with_statistics_and_verbose() {
    let report = diagnostic_report("<stdin>", false);

    let output = render_text_report(
        &report,
        false,
        &Cli {
            statistics: true,
            verbose: true,
            ..Cli::default()
        },
        Locale::En,
    );

    assert!(output.contains("<stdin>:1:1 MD018 No space after hash"));
    assert!(output.contains("files: 1, files_with_issues: 1, issues: 1"));
    assert!(output.contains("command: check"));
}

#[test]
fn quiet_text_report_suppresses_diagnostics_but_keeps_statistics() {
    let report = diagnostic_report("README.md", true);

    let output = render_text_report(
        &report,
        false,
        &Cli {
            quiet: true,
            statistics: true,
            ..Cli::default()
        },
        Locale::En,
    );

    assert!(!output.contains("MD018"));
    assert!(output.contains("issues: 1"));
}

#[test]
fn text_report_uses_selected_japanese_locale() {
    let report = diagnostic_report("README.md", false);

    let output = render_text_report(&report, false, &Cli::default(), Locale::Ja);

    assert!(output.contains("README.md:1:1 MD018 ATX 見出し"));
}

mod json;
