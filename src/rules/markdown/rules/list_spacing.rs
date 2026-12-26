use crate::rules::markdown::helpers::RuleHelpers;
use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
use crate::rules::markdown::{DiagnosticSeverity, DocumentContext, MarkdownRule};

/// MD030 / list-marker-space - Spaces after list markers.
pub struct ListMarkerSpaceRule;

impl ConfiguredRule for ListMarkerSpaceRule {
    const ID: &'static str = "MD030";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        let meta = self.official_meta().expect("always Some for MD030");
        let spacing = MarkerSpacing::read(settings)?;
        let mut diagnostics = Vec::new();
        for (i, line) in ctx.lines().iter().enumerate() {
            if ctx.is_literal_block_line(i) {
                continue;
            }
            let line = line.text;

            if let Some(marker) = list_marker(line) {
                let mut after = line[marker.spaces_start..].chars();
                let spaces = after.by_ref().take_while(|c| c.is_whitespace()).count();
                let target = spacing.target(marker.kind, is_multiline(ctx, i));
                if spaces != target {
                    let fix = marker_spacing_fix(i, marker.spaces_start, spaces, target);
                    RuleHelpers::push_diag_with_fix(
                        &mut diagnostics,
                        ctx.file_path(),
                        i,
                        line,
                        &meta,
                        DiagnosticSeverity::Warning,
                        Some(fix),
                    );
                }
            }
        }

        Ok(diagnostics)
    }
}

fn marker_spacing_fix(
    line: usize,
    start: usize,
    spaces: usize,
    target: usize,
) -> crate::rules::markdown::types::DiagnosticFix {
    crate::rules::markdown::types::DiagnosticFix {
        start_line: line + 1,
        start_column: start + 1,
        end_line: line + 1,
        end_column: start + spaces + 1,
        replacement: " ".repeat(target),
    }
}

#[derive(Clone, Copy)]
enum MarkerKind {
    Ordered,
    Unordered,
}

struct ListMarker {
    kind: MarkerKind,
    spaces_start: usize,
}

fn list_marker(line: &str) -> Option<ListMarker> {
    let trimmed = line.trim_start();
    let leading = line.len() - trimmed.len();
    let mut chars = trimmed.chars();
    let first = chars.next()?;

    if matches!(first, '-' | '*' | '+') && chars.next()?.is_whitespace() {
        return Some(ListMarker {
            kind: MarkerKind::Unordered,
            spaces_start: leading + 1,
        });
    }

    if first.is_ascii_digit() {
        let dot_pos = trimmed.find('.')?;
        let prefix = &trimmed[..dot_pos];
        if prefix.chars().all(|c| c.is_ascii_digit())
            && trimmed[dot_pos + 1..]
                .chars()
                .next()
                .is_some_and(char::is_whitespace)
        {
            return Some(ListMarker {
                kind: MarkerKind::Ordered,
                spaces_start: leading + dot_pos + 1,
            });
        }
    }

    None
}

struct MarkerSpacing {
    ol_multi: usize,
    ol_single: usize,
    ul_multi: usize,
    ul_single: usize,
}

impl MarkerSpacing {
    fn read(settings: Settings<'_>) -> Result<Self, crate::Error> {
        Ok(Self {
            ol_multi: settings.read("ol_multi", 1)?,
            ol_single: settings.read("ol_single", 1)?,
            ul_multi: settings.read("ul_multi", 1)?,
            ul_single: settings.read("ul_single", 1)?,
        })
    }

    fn target(&self, kind: MarkerKind, multiline: bool) -> usize {
        match (kind, multiline) {
            (MarkerKind::Ordered, true) => self.ol_multi,
            (MarkerKind::Ordered, false) => self.ol_single,
            (MarkerKind::Unordered, true) => self.ul_multi,
            (MarkerKind::Unordered, false) => self.ul_single,
        }
    }
}

fn is_multiline(ctx: &DocumentContext<'_>, index: usize) -> bool {
    let Some(current) = ctx.lines().get(index) else {
        return false;
    };
    let current_indent = current.text.len() - current.text.trim_start().len();
    let Some(next) = ctx.lines().get(index + 1) else {
        return false;
    };
    let next_trimmed = next.text.trim_start();
    if next_trimmed.is_empty() || RuleHelpers::is_list_item(next_trimmed) {
        return false;
    }
    next.text.len() - next_trimmed.len() > current_indent
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RuleConfig;
    use std::path::Path;

    #[test]
    fn reports_extra_space_after_list_marker() {
        let rule = ListMarkerSpaceRule;
        let content = "-  item\n1.  item";
        let diagnostics = rule.evaluate(Path::new("doc.md"), content);
        assert_eq!(diagnostics.len(), 2);
        assert!(diagnostics
            .iter()
            .all(|diagnostic| diagnostic.fix_info.is_some()));
    }

    #[test]
    fn fixes_to_configured_single_line_spacing() {
        let rule = ListMarkerSpaceRule;
        let config = RuleConfig {
            enabled: true,
            properties: [("ul_single".to_string(), "2".to_string())].into(),
        };
        let diagnostics = rule.evaluate_configured(Path::new("doc.md"), "- item", Some(&config));

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(
            diagnostics[0]
                .fix_info
                .as_ref()
                .expect("configured spacing should be fixable")
                .replacement,
            "  "
        );
    }
}
