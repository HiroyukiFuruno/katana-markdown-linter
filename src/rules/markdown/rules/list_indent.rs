use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
mod state;

use crate::rules::markdown::{DocumentContext, MarkdownRule};
use state::ListParents;

/// MD007 / ul-indent — Unordered list indentation.
pub struct UnorderedListIndentRule;

impl ConfiguredRule for UnorderedListIndentRule {
    const ID: &'static str = "MD007";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        let meta = self.official_meta().expect("always Some for MD007");
        let mut diagnostics = Vec::new();
        let indent = settings.read("indent", 2)?;
        let mut parents = ListParents::default();
        for (i, line) in ctx.lines().iter().enumerate() {
            parents.check_line(ctx, i, line.text, indent, &meta, &mut diagnostics);
        }

        Ok(diagnostics)
    }
}
