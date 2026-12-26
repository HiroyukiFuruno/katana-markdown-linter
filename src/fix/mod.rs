use crate::types::{FixResult, LintResult};

use edits::{Edit, EditSelection};

mod edits;
mod engine;
mod plan;
mod policy;
mod position;
pub(crate) use engine::{FixEngine, DEFAULT_MAX_FIX_PASSES};
pub(crate) use position::LineOffsetIndex;

pub(crate) struct FixApplicator;

impl FixApplicator {
    pub(crate) fn has_effective(
        results: &[LintResult],
        content: &str,
        include_unsafe: bool,
    ) -> bool {
        Self::apply(results, content, include_unsafe).applied_fixes > 0
    }

    pub(crate) fn apply(results: &[LintResult], content: &str, include_unsafe: bool) -> FixResult {
        let line_index = LineOffsetIndex::new(content);

        let edits = results
            .iter()
            .filter_map(|result| Edit::from_diagnostic(result, &line_index, include_unsafe))
            .collect();
        let mut selection = EditSelection::non_overlapping(edits, content);
        plan::retain_semantics(&mut selection.accepted, &mut selection.skipped, content);

        FixResult {
            content: plan::render(content, selection.accepted.iter()),
            applied_fixes: selection.accepted.len(),
            details: selection.details(),
        }
    }
}

#[cfg(test)]
fn offset_for_position(content: &str, line: usize, column: usize) -> Option<usize> {
    LineOffsetIndex::new(content).offset_for_position(line, column)
}

#[cfg(test)]
mod tests;
