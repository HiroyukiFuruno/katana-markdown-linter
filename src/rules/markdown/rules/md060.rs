use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
mod evaluate;
mod format;
mod matching;
mod options;

use crate::rules::markdown::{DocumentContext, MarkdownRule};
use options::TableStyleOptions;

pub struct TableColumnStyleRule;

impl ConfiguredRule for TableColumnStyleRule {
    const ID: &'static str = "MD060";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        let meta = self.official_meta().expect("always Some for MD060");
        let options = TableStyleOptions::from_config(settings)?;
        Ok(ctx
            .tables()
            .iter()
            .filter_map(|table| evaluate::evaluate_table(ctx, &meta, &options, table))
            .collect())
    }
}

#[cfg(test)]
mod tests;
