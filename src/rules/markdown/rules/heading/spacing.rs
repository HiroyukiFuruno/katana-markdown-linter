use crate::rules::markdown::config::LineCounts;
use crate::rules::markdown::document::{Heading, LineInfo};
use crate::rules::markdown::helpers::RuleHelpers;
use crate::rules::markdown::settings::{Evaluation, Settings};
use crate::rules::markdown::types::DiagnosticFix;
use crate::rules::markdown::{DiagnosticSeverity, DocumentContext, OfficialRuleMeta};
use crate::Error;

struct Spacing {
    above: LineCounts,
    below: LineCounts,
    include_front_matter: bool,
}

impl Spacing {
    fn read(settings: &Settings<'_>) -> Result<Self, Error> {
        Ok(Self {
            above: read_lines(settings, "lines_above")?,
            below: read_lines(settings, "lines_below")?,
            include_front_matter: settings.read("include_front_matter", false)?,
        })
    }

    fn deficits(&self, ctx: &DocumentContext<'_>, heading: &Heading<'_>) -> (usize, usize) {
        let level = heading.level;
        let above = (0..heading.line).rev();
        let below = heading.line + 1..ctx.lines().len();
        (
            self.missing(ctx, above, self.above.at(level)),
            self.missing(ctx, below, self.below.at(level)),
        )
    }

    fn missing(
        &self,
        ctx: &DocumentContext<'_>,
        indices: impl Iterator<Item = usize>,
        needed: usize,
    ) -> usize {
        for (count, i) in indices.take(needed).enumerate() {
            if !is_blank(ctx, i, self.include_front_matter) {
                return needed - count;
            }
        }
        0
    }
}

fn read_lines(settings: &Settings<'_>, key: &str) -> Result<LineCounts, Error> {
    let Some(raw) = settings.raw(key) else {
        return Ok(LineCounts::default());
    };
    let value = serde_json::from_str(raw).map_err(|err| settings.invalid(key, err))?;
    LineCounts::parse(key, &value)
        .ok_or_else(|| settings.invalid(key, "expected integers greater than or equal to -1"))
}

pub(super) fn check_headings(
    ctx: &DocumentContext<'_>,
    settings: &Settings<'_>,
    meta: &OfficialRuleMeta,
) -> Evaluation {
    let spacing = Spacing::read(settings)?;
    let mut diagnostics = Vec::new();
    let mut previous = None;
    for heading in ctx.headings() {
        let i = heading.line;
        if !spacing.include_front_matter && is_front_matter_line(ctx, i) {
            continue;
        }
        let (before, after) = spacing.deficits(ctx, heading);
        if before > 0 || after > 0 {
            let added = shared_gap(ctx, previous, i, spacing.include_front_matter);
            let fix = edit(i, ctx.lines()[i].text, before.saturating_sub(added), after)?;
            RuleHelpers::push_diag_with_fix(
                &mut diagnostics,
                ctx.file_path(),
                i,
                ctx.lines()[i].text,
                meta,
                DiagnosticSeverity::Warning,
                fix,
            );
        }
        previous = Some((i, after));
    }
    Ok(diagnostics)
}

fn shared_gap(
    ctx: &DocumentContext<'_>,
    previous: Option<(usize, usize)>,
    current: usize,
    front: bool,
) -> usize {
    let Some((line, added)) = previous else {
        return 0;
    };
    if added > 0 && (line + 1..current).all(|i| is_blank(ctx, i, front)) {
        return added;
    }
    0
}

fn edit(i: usize, text: &str, before: usize, after: usize) -> Result<Option<DiagnosticFix>, Error> {
    if before == 0 && after == 0 {
        return Ok(None);
    }
    let size = text
        .len()
        .checked_add(before)
        .and_then(|n| n.checked_add(after))
        .ok_or_else(|| Error::new("MD022: spacing edit is too large"))?;
    let mut replacement = String::new();
    replacement
        .try_reserve_exact(size)
        .map_err(|err| Error::new(format!("MD022: {err}")))?;
    replacement.extend(std::iter::repeat_n('\n', before));
    replacement.push_str(text);
    replacement.extend(std::iter::repeat_n('\n', after));
    Ok(Some(DiagnosticFix {
        start_line: i + 1,
        start_column: 1,
        end_line: i + 1,
        end_column: text.len() + 1,
        replacement,
    }))
}

fn is_blank(ctx: &DocumentContext<'_>, i: usize, include_front_matter: bool) -> bool {
    if !include_front_matter && is_front_matter_line(ctx, i) {
        return true;
    }
    let line: &LineInfo<'_> = &ctx.lines()[i];
    let trimmed = line.text.trim();
    trimmed.is_empty() || (trimmed.starts_with("<!--") && trimmed.ends_with("-->"))
}

fn is_front_matter_line(ctx: &DocumentContext<'_>, line_index: usize) -> bool {
    let Some(front_matter) = ctx.front_matter() else {
        return false;
    };
    ctx.lines().get(line_index).is_some_and(|line| {
        front_matter.start <= line.content_range.start && line.full_range.end <= front_matter.end
    })
}
