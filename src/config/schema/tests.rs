use super::*;

#[test]
fn schema_contains_rule_property_metadata() {
    let schema = ConfigSchema::markdownlint_config_schema();
    let metadata = crate::rules::markdown::catalog::get_official_meta("MD043")
        .expect("MD043 metadata should be generated");
    let headings = metadata
        .properties
        .iter()
        .find(|property| property.key == "headings")
        .expect("MD043 headings metadata should be generated");
    assert_eq!(headings.prop_type, RulePropertyType::StringArray);
    assert_eq!(headings.default_value, "null");

    assert_eq!(schema["properties"]["default"]["type"], "boolean");
    assert_eq!(
        schema["properties"]["MD043"]["anyOf"][1]["properties"]["headings"]["type"],
        json!(["array", "null"])
    );
    assert!(
        schema["properties"]["MD043"]["anyOf"][1]["properties"]["headings"]["default"].is_null()
    );
    assert_eq!(
        schema["properties"]["MD007"]["anyOf"][1]["properties"]["indent"]["default"],
        2
    );
    assert_eq!(
        schema["properties"]["MD033"]["anyOf"][1]["properties"]["allowed_elements"]["items"]
            ["type"],
        "string"
    );
}
