mod counts;
mod error;
mod jsonc;
mod load;
mod options;
mod property;
mod types;
mod validate;

pub(crate) use counts::LineCounts;
pub use error::{ConfigError, ConfigErrorKind};
pub(crate) use property::ENABLED_RULE_PROPERTY;
pub use types::MarkdownLintConfig;

#[cfg(test)]
mod tests;
