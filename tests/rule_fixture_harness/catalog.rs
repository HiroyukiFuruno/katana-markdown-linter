use super::*;

#[derive(serde::Deserialize)]
struct Parameter {
    key: String,
    value_type: String,
    default_value: String,
    values: Vec<String>,
}

fn parameters(rule: &Value) -> BTreeMap<String, (String, String, Vec<String>)> {
    let data: Vec<Parameter> = serde_json::from_value(rule["parameters"].clone())
        .expect("each parameter must be complete");
    let mut parameters = BTreeMap::new();
    for entry in data {
        let value = (entry.value_type, entry.default_value, entry.values);
        assert!(
            parameters.insert(entry.key, value).is_none(),
            "duplicate parameter"
        );
    }
    parameters
}

fn is_fixable(rule: &Value) -> bool {
    match rule.get("fixable") {
        Some(Value::Bool(value)) => *value,
        Some(Value::Null) => false,
        _ => panic!("fixable must be a boolean or explicit null"),
    }
}

#[test]
fn fixable_rule_set_is_explicit_in_matrix() {
    let matrix = matrix();
    let actual = rules(&matrix)
        .iter()
        .filter(|rule| is_fixable(rule))
        .map(|rule| rule_id(rule).to_string())
        .collect::<BTreeSet<_>>();
    let expected = katana_markdown_linter::RuleCatalogService::available_rules()
        .into_iter()
        .filter(|rule| rule.fixable)
        .map(|rule| rule.id)
        .collect::<BTreeSet<_>>();

    assert_eq!(actual, expected);
}

#[test]
fn matrix_markdown_summary_matches_json_counts() {
    let matrix = matrix();
    let markdown = include_str!("../fixtures/rule-fixture-matrix.md");
    let expected_manual = matrix["summary"]["manual_required"]
        .as_u64()
        .expect("summary should contain manual_required");
    assert!(
        markdown.contains(&format!("- manual required: {expected_manual}")),
        "markdown summary manual_required should match JSON"
    );
}

#[test]
fn fixture_matrix_parameters_match_upstream_docs() {
    let matrix = matrix();
    let upstream =
        katana_markdown_linter::upstream::UpstreamDocumentService::load_catalog_from_dir(
            Path::new("upstream_docs"),
        )
        .expect("upstream docs should load");
    let upstream_params = upstream
        .rules
        .iter()
        .map(|rule| {
            let params = rule
                .properties
                .iter()
                .map(|property| {
                    (
                        property.key.clone(),
                        (
                            property.value_type.clone(),
                            property.default_value.clone().unwrap_or_default(),
                            property.values.clone(),
                        ),
                    )
                })
                .collect::<BTreeMap<_, _>>();
            (rule.id.as_str(), params)
        })
        .collect::<BTreeMap<_, _>>();

    for rule in rules(&matrix) {
        let actual = parameters(rule);
        let expected = upstream_params
            .get(rule_id(rule))
            .unwrap_or_else(|| panic!("{} missing upstream parameters", rule_id(rule)));
        assert_eq!(
            &actual,
            expected,
            "{} parameters drifted from upstream_docs",
            rule_id(rule)
        );
    }
}

#[test]
fn fixable_rules_without_fix_fixtures_explain_why() {
    let matrix = matrix();
    let unsupported = rules(&matrix)
        .iter()
        .filter(|rule| is_fixable(rule))
        .filter(|rule| cases(rule, "fix").next().is_none())
        .collect::<Vec<_>>();

    for rule in unsupported {
        let manual_required = rule["manual_required"]
            .as_array()
            .expect("manual_required should be an array");
        assert!(
            manual_required.iter().any(|reason| {
                reason.as_str().is_some_and(|value| {
                    value.starts_with("fix unsupported:")
                        || value.starts_with("fix requires:")
                        || value.starts_with("fix deferred:")
                })
            }),
            "{} should explain why fix is unsupported or gated",
            rule_id(rule)
        );
    }
}

#[test]
fn fixable_rules_without_fix_fixtures_have_explicit_metadata() {
    let matrix = matrix();
    let unsupported = rules(&matrix)
        .iter()
        .filter(|rule| is_fixable(rule))
        .filter(|rule| cases(rule, "fix").next().is_none())
        .map(rule_id)
        .collect::<BTreeSet<_>>();
    let expected = BTreeSet::<&str>::new();

    assert_eq!(unsupported, expected);
    for rule in rules(&matrix)
        .iter()
        .filter(|rule| unsupported.contains(rule_id(rule)))
    {
        let manual_required = rule["manual_required"]
            .as_array()
            .expect("manual_required should be an array");
        assert!(
            manual_required.iter().any(|reason| reason
                .as_str()
                .is_some_and(|value| value.starts_with("fix unsupported:"))),
            "{} should explain why fix is unsupported",
            rule_id(rule)
        );
    }
}
