use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
use crate::rules::markdown::{
    DiagnosticRange, DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule,
    OfficialRuleMeta, SourceRange,
};

/// MD044 / proper-names — Proper names.
pub struct ProperNamesRule;

impl ConfiguredRule for ProperNamesRule {
    const ID: &'static str = "MD044";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        let meta = self.official_meta().expect("always Some for MD044");
        let include_code_blocks = settings.read("code_blocks", true)?;
        let names = settings.read("names", Vec::<String>::new())?;
        if names.is_empty() {
            return Ok(Vec::new());
        }

        let mut diagnostics = Vec::new();
        for (i, line) in ctx.lines().iter().enumerate() {
            if ctx.is_code_line(i) && !include_code_blocks {
                continue;
            }
            for (start, end, replacement) in
                proper_name_fixes(ctx, i, line.text, &names, !include_code_blocks)
            {
                diagnostics.push(proper_name_diagnostic(
                    ctx,
                    line.number,
                    start,
                    end,
                    replacement,
                    &meta,
                ));
            }
        }
        Ok(diagnostics)
    }
}

fn proper_name_diagnostic(
    ctx: &DocumentContext<'_>,
    line: usize,
    start: usize,
    end: usize,
    replacement: String,
    meta: &OfficialRuleMeta,
) -> MarkdownDiagnostic {
    MarkdownDiagnostic {
        file: ctx.file_path().to_path_buf(),
        severity: DiagnosticSeverity::Warning,
        range: DiagnosticRange {
            start_line: line,
            start_column: start + 1,
            end_line: line,
            end_column: end + 1,
        },
        message: meta.description.to_string(),
        rule_id: meta.code.to_string(),
        official_meta: Some(meta.clone()),
        fix_info: Some(crate::rules::markdown::types::DiagnosticFix {
            start_line: line,
            start_column: start + 1,
            end_line: line,
            end_column: end + 1,
            replacement,
        }),
    }
}

fn proper_name_fixes(
    ctx: &DocumentContext<'_>,
    line_index: usize,
    line: &str,
    names: &[String],
    skip_inline_code: bool,
) -> Vec<(usize, usize, String)> {
    let mut fixes = Vec::new();
    let line_start = ctx.lines()[line_index].content_range.start;
    for correct in names {
        let incorrect = correct.to_lowercase();
        for (start, matched) in line.match_indices(&incorrect) {
            if matched == correct {
                continue;
            }
            let end = start + matched.len();
            let range = SourceRange {
                start: line_start + start,
                end: line_start + end,
            };
            if is_word_boundary(line, start, end)
                && !ctx.overlaps_raw_html(range)
                && !(skip_inline_code && line.contains('`') && ctx.is_inside_inline_code(range))
            {
                fixes.push((start, end, correct.clone()));
            }
        }
    }
    fixes
}

fn is_word_boundary(line: &str, start: usize, end: usize) -> bool {
    let bytes = line.as_bytes();
    let before = start
        .checked_sub(1)
        .and_then(|idx| bytes.get(idx))
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_');
    let after = bytes
        .get(end)
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_');
    !before && !after
}
