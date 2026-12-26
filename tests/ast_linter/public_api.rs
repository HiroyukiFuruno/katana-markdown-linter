use super::*;

#[test]
fn ast_linter_public_api_surface_is_explicit() {
    let lib = read_workspace_file("src/lib.rs");
    let linter_core = read_workspace_file("src/linter/core.rs");
    let linter_catalog = read_workspace_file("src/linter/catalog.rs");
    let formatter = read_workspace_file("src/formatter.rs");
    let i18n = read_workspace_file("src/i18n.rs");
    let required = [
        (&linter_core, "pub struct MarkdownLinter;"),
        (&linter_core, "pub fn lint(content: &str, options: &LintOptions)"),
        (&linter_core, "pub fn fix(content: &str, options: &LintOptions)"),
        (&linter_core, "pub fn fix_with_results(content: &str, results: &[LintResult])"),
        (&linter_catalog, "pub struct RuleCatalogService;"),
        (&linter_catalog, "pub fn available_rules() -> Vec<RuleMeta>"),
        (
            &linter_catalog,
            "pub fn localized_available_rules(language_code: &str) -> Vec<RuleMeta>",
        ),
        (&linter_catalog, "pub fn implemented_rules() -> Vec<RuleMeta>"),
        (&linter_catalog, "pub fn missing_rules() -> Vec<RuleMeta>"),
        (&linter_catalog, "pub fn rule_catalog() -> catalog::RuleCatalog"),
        (&formatter, "pub struct MarkdownFormatter;"),
        (&formatter, "pub fn format_markdown("),
        (&formatter, "pub fn layout_lint_options() -> LintOptions"),
        (&i18n, "pub struct I18nRuleDescriptionService;"),
        (&i18n, "pub fn localized_rule_description("),
        (&lib, "pub use config::{ConfigError, ConfigErrorKind, ConfigLoader, MarkdownLintConfig};"),
        (&lib, "pub use i18n::{"),
        (&lib, "Locale, LocaleError, LocaleService"),
        (&lib, "LocalizedDiagnostic"),
        (&lib, "Fix, FixDetail, FixResult, FixSafety, LintOptions, LintResult, Range, RuleConfig, RuleMeta,"),
    ];
    let mut violations = required
        .iter()
        .filter(|(content, required)| !content.contains(*required))
        .map(|(_, required)| format!("public API surface missing `{required}`"))
        .collect::<Vec<_>>();

    let catalog = katana_markdown_linter::RuleCatalogService::rule_catalog();
    if !catalog.active_rules().any(|rule| rule.id == "MD001") {
        violations.push("rule catalog: missing MD001 active rule".to_string());
    }
    if !catalog.active_rules().any(|rule| rule.id == "MD060") {
        violations.push("rule catalog: missing MD060 active rule".to_string());
    }
    if !katana_markdown_linter::RuleCatalogService::missing_rules().is_empty() {
        violations
            .push("public API: missing_rules must stay empty after full rule parity".to_string());
    }

    assert_no_violations("public-api-surface", violations);
}

#[test]
fn ast_linter_i18n_translation_coverage_is_complete_for_supported_locales() {
    let mut violations = Vec::new();
    for locale in katana_markdown_linter::LocaleService::supported_locales() {
        if katana_markdown_linter::i18n::MessageCatalog::catalog_keys(
            katana_markdown_linter::Locale::En,
        ) != katana_markdown_linter::i18n::MessageCatalog::catalog_keys(*locale)
        {
            violations.push(format!(
                "i18n: catalog key set differs for {}",
                locale.code()
            ));
        }
    }

    for rule in katana_markdown_linter::RuleCatalogService::available_rules() {
        for locale in katana_markdown_linter::LocaleService::supported_locales() {
            if *locale == katana_markdown_linter::Locale::En {
                continue;
            }
            if !katana_markdown_linter::I18nRuleDescriptionService::has_rule_description_translation(
                &rule.id, *locale,
            ) {
                violations.push(format!(
                    "i18n: missing {} rule description for {}",
                    locale.code(),
                    rule.id
                ));
            }
            let localized = rule.localized_description(locale.code());
            if localized == rule.description {
                violations.push(format!(
                    "i18n: {} rule description is an English copy for {}",
                    locale.code(),
                    rule.id
                ));
            }
        }
    }

    assert_no_violations("i18n-translation-coverage", violations);
}
