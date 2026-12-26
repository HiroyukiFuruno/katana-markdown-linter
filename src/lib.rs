//! `katana-markdown-linter` library.

pub mod catalog;
pub mod cli;
pub mod config;
pub mod fix;
pub mod formatter;
pub mod i18n;
pub mod linter;
pub mod lsp;
pub mod parser;
pub mod rules;
pub mod types;
pub mod upstream;

pub use config::{ConfigError, ConfigErrorKind, ConfigLoader, MarkdownLintConfig};
pub use formatter::{FormatOptions, FormatResult, MarkdownFormatter};
pub use i18n::{
    I18nRuleDescriptionService, Locale, LocaleError, LocaleService, LocalizedDiagnostic,
    MessageCatalog,
};
pub use linter::{Error, MarkdownLinter, RuleCatalogService};
pub use types::{
    Fix, FixDetail, FixResult, FixSafety, LintOptions, LintResult, Range, RuleConfig, RuleMeta,
    Severity,
};

#[cfg(test)]
mod tests;
