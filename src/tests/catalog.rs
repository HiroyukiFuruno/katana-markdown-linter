use super::*;

#[test]
fn available_rules_exposes_official_rules() {
    let rules = RuleCatalogService::available_rules();
    assert!(rules.iter().any(|rule| rule.id == "MD001"));
    assert!(rules.iter().any(|rule| rule.id == "MD060"));
    let ids = rules.iter().map(|rule| rule.id.clone()).collect::<Vec<_>>();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(ids, sorted);
}

#[test]
fn rule_meta_exposes_localized_description_helper() {
    let rule = RuleCatalogService::available_rules()
        .into_iter()
        .find(|rule| rule.id == "MD003")
        .expect("MD003 should be in public catalog");

    assert_eq!(
        rule.localized_description("ja-JP"),
        "見出しのスタイルを統一してください"
    );
    assert_eq!(
        rule.localized_description("fr-FR"),
        "Conservez un style de titre cohérent"
    );
    assert_eq!(LocaleService::resolve_code_or("sv", Locale::Ja), Locale::Ja);
}

#[test]
fn localized_catalog_api_preserves_metadata_and_localizes_descriptions() {
    let english = RuleCatalogService::rule_catalog();
    let japanese = RuleCatalogService::localized_rule_catalog("ja-JP");
    let en_md003 = english
        .active
        .iter()
        .find(|rule| rule.id == "MD003")
        .expect("MD003 should exist");
    let ja_md003 = japanese
        .active
        .iter()
        .find(|rule| rule.id == "MD003")
        .expect("MD003 should exist");

    assert_eq!(en_md003.id, ja_md003.id);
    assert_eq!(en_md003.docs_url, ja_md003.docs_url);
    assert_eq!(ja_md003.description, "見出しのスタイルを統一してください");

    let rules = RuleCatalogService::localized_available_rules("ja");
    assert!(
        rules
            .iter()
            .any(|rule| rule.id == "MD003"
                && rule.description == "見出しのスタイルを統一してください")
    );
}

#[test]
fn rule_catalog_exposes_active_and_empty_lifecycle_buckets() {
    let catalog = RuleCatalogService::rule_catalog();
    assert!(catalog.active_rules().any(|rule| rule.id == "MD001"));
    assert!(catalog.deprecated.is_empty());
    assert!(catalog.removed.is_empty());
}

#[test]
fn cached_rule_registries_match_owned_compatibility_apis() {
    let official = rules::markdown::MarkdownLinterOps::official_rules();
    let same_official = rules::markdown::MarkdownLinterOps::official_rules();
    assert!(std::ptr::eq(official, same_official));
    assert_eq!(
        official.len(),
        rules::markdown::MarkdownLinterOps::get_official_rules().len()
    );

    let configurable = rules::markdown::MarkdownLinterOps::user_configurable_rules();
    let same_configurable = rules::markdown::MarkdownLinterOps::user_configurable_rules();
    assert!(std::ptr::eq(configurable, same_configurable));
    assert_eq!(
        configurable.len(),
        rules::markdown::MarkdownLinterOps::get_user_configurable_rules().len()
    );

    let meta_map = rules::markdown::MarkdownLinterOps::user_configurable_rule_meta_map();
    let same_meta_map = rules::markdown::MarkdownLinterOps::user_configurable_rule_meta_map();
    assert!(std::ptr::eq(meta_map, same_meta_map));
    assert_eq!(meta_map.len(), configurable.len());
    assert!(meta_map.contains_key("MD060"));
    assert!(!meta_map.contains_key("md-broken-link"));
}

#[test]
fn cached_config_validation_matches_owned_rule_validation() {
    let config = MarkdownLintConfig {
        raw: json!({
            "default": true,
            "MD013": false,
            "MD999": true
        }),
    };
    let owned = rules::markdown::MarkdownLinterOps::get_user_configurable_rules();
    assert_eq!(config.validate(&owned), config.validate_cached_rules());
}

#[test]
fn implemented_rules_and_error_display_are_public_api() {
    let rules = RuleCatalogService::implemented_rules();
    assert!(rules.iter().any(|rule| rule.id == "MD001"));
    assert!(rules.iter().any(|rule| !rule.docs_url.is_empty()));

    let error = Error::new("sample error");
    assert_eq!(error.to_string(), "sample error");
}

#[test]
fn config_validate_is_exposed_from_root() {
    let config = MarkdownLintConfig {
        raw: json!({
        "default": true,
        "MD999": true
        }),
    };
    let errors = config.validate(&[]);
    assert!(errors
        .iter()
        .any(|error| matches!(error.kind, ConfigErrorKind::UnknownRule)));
}

#[test]
fn missing_rules_exposes_stubbed_official_rules() {
    let rules = RuleCatalogService::missing_rules();
    assert!(!rules.iter().any(|rule| rule.id == "MD001"));
    assert!(!rules.iter().any(|rule| rule.id == "MD024"));
    assert!(!rules.iter().any(|rule| rule.id == "MD030"));
    assert!(!rules.iter().any(|rule| rule.id == "MD031"));
    assert!(!rules.iter().any(|rule| rule.id == "MD005"));
    assert!(!rules.iter().any(|rule| rule.id == "MD056"));
}

#[test]
fn missing_rules_are_empty() {
    assert!(RuleCatalogService::missing_rules().is_empty());
}
