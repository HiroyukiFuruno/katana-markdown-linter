use crate::rules::markdown::settings::Settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TableStyle {
    Aligned,
    Compact,
    Tight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ConfiguredStyle {
    Any,
    Style(TableStyle),
}

pub(super) struct TableStyleOptions {
    pub(super) style: ConfiguredStyle,
    pub(super) aligned_delimiter: bool,
}

impl TableStyleOptions {
    pub(super) fn from_config(settings: Settings<'_>) -> Result<Self, crate::Error> {
        let style = match settings.raw("style") {
            Some("aligned") => ConfiguredStyle::Style(TableStyle::Aligned),
            Some("compact") => ConfiguredStyle::Style(TableStyle::Compact),
            Some("tight") => ConfiguredStyle::Style(TableStyle::Tight),
            None | Some("any") => ConfiguredStyle::Any,
            Some(value) => return Err(settings.invalid("style", value)),
        };
        Ok(Self {
            style,
            aligned_delimiter: settings.read("aligned_delimiter", false)?,
        })
    }
}
