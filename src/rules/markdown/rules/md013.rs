use crate::rules::markdown::helpers::RuleHelpers;
use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
use crate::rules::markdown::{DiagnosticSeverity, DocumentContext, MarkdownRule};

const DEFAULT_LINE_LENGTH: usize = 80;

/// MD013 / line-length — Line length.
pub struct LineLengthRule;

impl ConfiguredRule for LineLengthRule {
    const ID: &'static str = "MD013";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        let meta = self.official_meta().expect("always Some for MD013");
        let options = LineLengthOptions::from_config(settings)?;
        let mut diagnostics = Vec::new();
        for (i, line) in ctx.lines().iter().enumerate() {
            let Some(limit) = options.limit_for(ctx, i) else {
                continue;
            };
            if is_line_too_long(line.text, limit, options.strict, options.stern) {
                RuleHelpers::push_diag(
                    &mut diagnostics,
                    ctx.file_path(),
                    i,
                    line.text,
                    &meta,
                    DiagnosticSeverity::Warning,
                );
            }
        }
        Ok(diagnostics)
    }
}

struct LineLengthOptions {
    line_length: usize,
    code_block_line_length: usize,
    heading_line_length: usize,
    code_blocks: bool,
    headings: bool,
    tables: bool,
    stern: bool,
    strict: bool,
}

impl LineLengthOptions {
    fn from_config(settings: Settings<'_>) -> Result<Self, crate::Error> {
        Ok(Self {
            line_length: settings.read("line_length", DEFAULT_LINE_LENGTH)?,
            code_block_line_length: settings.read("code_block_line_length", DEFAULT_LINE_LENGTH)?,
            heading_line_length: settings.read("heading_line_length", DEFAULT_LINE_LENGTH)?,
            code_blocks: settings.read("code_blocks", true)?,
            headings: settings.read("headings", true)?,
            tables: settings.read("tables", true)?,
            stern: settings.read("stern", false)?,
            strict: settings.read("strict", false)?,
        })
    }

    fn limit_for(&self, ctx: &DocumentContext<'_>, line_index: usize) -> Option<usize> {
        if ctx.is_code_line(line_index) {
            return self.code_blocks.then_some(self.code_block_line_length);
        }
        if ctx
            .headings()
            .iter()
            .any(|heading| heading.line == line_index)
        {
            return self.headings.then_some(self.heading_line_length);
        }
        if ctx
            .tables()
            .iter()
            .any(|table| (table.start_line..=table.end_line).contains(&line_index))
        {
            return self.tables.then_some(self.line_length);
        }
        Some(self.line_length)
    }
}

fn is_line_too_long(line: &str, limit: usize, strict: bool, stern: bool) -> bool {
    if line.len() <= limit {
        return false;
    }
    if strict {
        return true;
    }
    let tail = tail_after_byte_limit(line, limit);
    if tail.chars().all(|ch| !ch.is_whitespace()) {
        return false;
    }
    stern || tail.chars().any(char::is_whitespace)
}

fn tail_after_byte_limit(line: &str, limit: usize) -> &str {
    if line.is_char_boundary(limit) {
        return &line[limit..];
    }
    match line.char_indices().find(|(index, _)| *index > limit) {
        Some((index, _)) => &line[index..],
        None => "",
    }
}

#[cfg(test)]
mod tests {
    use super::LineLengthRule;
    use crate::rules::markdown::MarkdownRule;
    use std::path::Path;

    #[test]
    fn handles_unicode_at_line_length_boundary_without_panicking() {
        let content = format!(
            "{}？ suffix keeps the line over the configured limit\n",
            "a".repeat(78)
        );
        let diagnostics = LineLengthRule.evaluate(Path::new("doc.md"), &content);

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule_id, "MD013");
    }
}
