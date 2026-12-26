use crate::rules::markdown::{
    DiagnosticRange, DiagnosticSeverity, MarkdownDiagnostic, OfficialRuleMeta,
};
use std::path::Path;

/* WHY: Section: Shared helper utilities for markdown rule implementations
=======================================================
  Grouped into struct+impl per coding-rules §1.1 (no public free functions).
  Extracted to stay within 200-line file limits per coding-rules §2.1. */

pub struct RuleHelpers;

impl RuleHelpers {
    /// Detect whether a line is a fenced code block delimiter.
    pub fn is_fence(trimmed: &str) -> bool {
        trimmed.starts_with("```") || trimmed.starts_with("~~~")
    }

    /// Detect whether a line is an ATX-style heading.
    pub fn is_atx_heading(trimmed: &str) -> bool {
        Self::get_heading_level(trimmed).is_some()
    }

    /// Detect whether a line is a list item (bullet or ordered).
    pub fn is_list_item(trimmed: &str) -> bool {
        Self::get_bullet_char(trimmed).is_some() || Self::get_ordered_number(trimmed).is_some()
    }

    /// Returns the bullet character if the line starts with one.
    pub fn get_bullet_char(trimmed: &str) -> Option<char> {
        let first = trimmed.chars().next()?;
        if (first == '-' || first == '*' || first == '+') && trimmed.get(1..2) == Some(" ") {
            return Some(first);
        }
        None
    }

    /// Returns the ordered list number prefix if present.
    pub fn get_ordered_number(trimmed: &str) -> Option<u32> {
        let dot_pos = trimmed.find('.')?;
        let after_marker = &trimmed[dot_pos + 1..];
        if !after_marker.is_empty() && !after_marker.starts_with(char::is_whitespace) {
            return None;
        }
        let prefix = &trimmed[..dot_pos];
        if prefix.is_empty() || !prefix.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        const DECIMAL_RADIX: u32 = 10;
        prefix.bytes().try_fold(0u32, |n, digit| {
            n.checked_mul(DECIMAL_RADIX)?
                .checked_add(u32::from(digit - b'0'))
        })
    }

    /// Push a diagnostic with standard structure.
    pub fn push_diag(
        diagnostics: &mut Vec<MarkdownDiagnostic>,
        file_path: &Path,
        line_idx: usize,
        line: &str,
        meta: &OfficialRuleMeta,
        severity: DiagnosticSeverity,
    ) {
        Self::push_diag_with_fix(diagnostics, file_path, line_idx, line, meta, severity, None);
    }

    /// Push a diagnostic with fix info.
    pub fn push_diag_with_fix(
        diagnostics: &mut Vec<MarkdownDiagnostic>,
        file_path: &Path,
        line_idx: usize,
        line: &str,
        meta: &OfficialRuleMeta,
        severity: DiagnosticSeverity,
        fix_info: Option<crate::rules::markdown::types::DiagnosticFix>,
    ) {
        diagnostics.push(MarkdownDiagnostic {
            file: file_path.to_path_buf(),
            severity,
            range: DiagnosticRange {
                start_line: line_idx + 1,
                start_column: 1,
                end_line: line_idx + 1,
                end_column: line.len().max(1),
            },
            message: meta.description.to_string(),
            rule_id: meta.code.to_string(),
            official_meta: Some(meta.clone()),
            fix_info,
        });
    }

    /// Returns ATX heading level (1-6) for a line, or None if not a heading.
    pub fn get_heading_level(line: &str) -> Option<usize> {
        let range = crate::rules::markdown::SourceRange {
            start: 0,
            end: line.len(),
        };
        crate::rules::markdown::document::parse_heading(
            0,
            &crate::rules::markdown::LineInfo {
                number: 1,
                text: line,
                content_range: range,
                full_range: range,
            },
        )
        .map(|heading| heading.level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_numbers_are_reported() {
        assert_eq!(RuleHelpers::get_ordered_number("12. item"), Some(12));
    }
}
