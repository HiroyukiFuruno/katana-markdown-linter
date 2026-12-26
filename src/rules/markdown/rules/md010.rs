use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
use crate::rules::markdown::{
    DiagnosticRange, DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule,
    OfficialRuleMeta,
};

/// MD010 / no-hard-tabs — Hard tabs.
pub struct NoHardTabsRule;

impl ConfiguredRule for NoHardTabsRule {
    const ID: &'static str = "MD010";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        let meta = self.official_meta().expect("always Some for MD010");
        let options = NoHardTabsOptions::from_config(settings)?;
        let mut diagnostics = Vec::new();
        for (i, line) in ctx.lines().iter().enumerate() {
            if ctx.is_code_line(i) && !options.code_blocks {
                continue;
            }
            for column in hard_tab_columns(line.text) {
                let start = line.content_range.start + column;
                if !options.code_blocks
                    && ctx.is_inside_inline_code(crate::rules::markdown::SourceRange {
                        start,
                        end: start + 1,
                    })
                {
                    continue;
                }
                diagnostics.push(hard_tab_diagnostic(
                    ctx,
                    line.number,
                    column,
                    options.spaces_per_tab,
                    &meta,
                ));
            }
        }
        Ok(diagnostics)
    }
}

fn hard_tab_diagnostic(
    ctx: &DocumentContext<'_>,
    line: usize,
    column: usize,
    spaces: usize,
    meta: &OfficialRuleMeta,
) -> MarkdownDiagnostic {
    MarkdownDiagnostic {
        file: ctx.file_path().to_path_buf(),
        severity: DiagnosticSeverity::Warning,
        range: DiagnosticRange {
            start_line: line,
            start_column: column + 1,
            end_line: line,
            end_column: column + 2,
        },
        message: meta.description.to_string(),
        rule_id: meta.code.to_string(),
        official_meta: Some(meta.clone()),
        fix_info: Some(crate::rules::markdown::types::DiagnosticFix {
            start_line: line,
            start_column: column + 1,
            end_line: line,
            end_column: column + 2,
            replacement: " ".repeat(spaces),
        }),
    }
}

struct NoHardTabsOptions {
    code_blocks: bool,
    spaces_per_tab: usize,
}

impl NoHardTabsOptions {
    fn from_config(settings: Settings<'_>) -> Result<Self, crate::Error> {
        Ok(Self {
            code_blocks: settings.read("code_blocks", true)?,
            spaces_per_tab: settings.read("spaces_per_tab", 1)?,
        })
    }
}

fn hard_tab_columns(line: &str) -> Vec<usize> {
    line.match_indices('\t').map(|(index, _)| index).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RuleConfig;
    use std::path::Path;

    #[test]
    fn fixes_hard_tabs_with_spaces() {
        let rule = NoHardTabsRule;
        let diagnostics = rule.evaluate(Path::new("doc.md"), "a\tb\tc");

        assert_eq!(diagnostics.len(), 2);
        let fix = diagnostics[0]
            .fix_info
            .as_ref()
            .expect("hard tab should be fixable");
        assert_eq!(fix.start_column, 2);
        assert_eq!(fix.end_column, 3);
        assert_eq!(fix.replacement, " ");
    }

    #[test]
    fn can_ignore_code_blocks_and_code_spans() {
        let rule = NoHardTabsRule;
        let config = RuleConfig {
            enabled: true,
            properties: [("code_blocks".to_string(), "false".to_string())]
                .into_iter()
                .collect(),
        };
        let diagnostics = rule.evaluate_context(
            &DocumentContext::new(Path::new("doc.md"), "```\na\tb\n```\n`a\tb`\n"),
            Some(&config),
        );

        assert!(diagnostics.is_empty());
    }
}
