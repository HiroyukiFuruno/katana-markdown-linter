use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
use crate::rules::markdown::{
    DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule, OfficialRuleMeta,
};
use std::collections::HashMap;

/// MD054 / link-style — Link style.
pub struct LinkStyleRule;

impl ConfiguredRule for LinkStyleRule {
    const ID: &'static str = "MD054";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        if settings.read("collapsed", true)? {
            return Ok(Vec::new());
        }

        let definitions = link_definitions(ctx);
        if !has_mixed_link_styles(ctx, &definitions) {
            return Ok(Vec::new());
        }

        let meta = self.official_meta().expect("always Some for MD054");
        Ok(collect_collapsed(ctx, &definitions, &meta))
    }
}

fn collect_collapsed(
    ctx: &DocumentContext<'_>,
    definitions: &HashMap<String, String>,
    meta: &OfficialRuleMeta,
) -> Vec<MarkdownDiagnostic> {
    let mut diagnostics = Vec::new();
    for reference in ctx
        .inline_links()
        .iter()
        .filter(|link| link.kind.is_collapsed_reference())
    {
        let Some(label) = reference.effective_label() else {
            continue;
        };
        let range = ctx.diagnostic_range(reference.full_range);
        diagnostics.push(collapsed_diagnostic(
            ctx,
            range,
            label,
            definitions.get(&label.to_lowercase()),
            meta,
        ));
    }

    diagnostics
}

fn has_mixed_link_styles(ctx: &DocumentContext<'_>, definitions: &HashMap<String, String>) -> bool {
    let has_inline = ctx.inline_links().iter().any(|link| link.kind.is_inline());
    let has_reference = !definitions.is_empty()
        || ctx
            .inline_links()
            .iter()
            .any(|link| link.kind.is_reference());
    has_inline && has_reference
}

fn collapsed_diagnostic(
    ctx: &DocumentContext<'_>,
    range: crate::rules::markdown::DiagnosticRange,
    label: &str,
    destination: Option<&String>,
    meta: &OfficialRuleMeta,
) -> MarkdownDiagnostic {
    let fix_info = destination.map(|destination| crate::rules::markdown::types::DiagnosticFix {
        start_line: range.start_line,
        start_column: range.start_column,
        end_line: range.end_line,
        end_column: range.end_column,
        replacement: format!("[{label}]({destination})"),
    });
    MarkdownDiagnostic {
        file: ctx.file_path().to_path_buf(),
        severity: DiagnosticSeverity::Warning,
        range,
        message: meta.description.to_string(),
        rule_id: meta.code.to_string(),
        official_meta: Some(meta.clone()),
        fix_info,
    }
}

fn link_definitions(ctx: &DocumentContext<'_>) -> HashMap<String, String> {
    let mut definitions = HashMap::new();
    for definition in ctx.reference_definitions() {
        if !definition.label.is_empty() && !definition.destination.is_empty() {
            definitions.insert(
                definition.label.to_lowercase(),
                definition.destination.to_string(),
            );
        }
    }
    definitions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RuleConfig;
    use std::path::Path;

    #[test]
    fn fixes_collapsed_reference_to_inline_when_definition_exists() {
        let rule = LinkStyleRule;
        let config = RuleConfig {
            enabled: true,
            properties: [("collapsed".to_string(), "false".to_string())]
                .into_iter()
                .collect(),
        };
        let diagnostics = rule.evaluate_configured(
            Path::new("doc.md"),
            "[inline](target)\n[ref][]\n[ref]: https://example.com\n",
            Some(&config),
        );

        assert_eq!(diagnostics.len(), 1);
        let fix = diagnostics[0]
            .fix_info
            .as_ref()
            .expect("collapsed reference should be fixable");
        assert_eq!(fix.replacement, "[ref](https://example.com)");
    }

    #[test]
    fn default_config_allows_collapsed_references() {
        let rule = LinkStyleRule;
        let diagnostics = rule.evaluate(
            Path::new("doc.md"),
            "[inline](target)\n[ref][]\n[ref]: https://example.com\n",
        );

        assert!(diagnostics.is_empty());
    }
}
