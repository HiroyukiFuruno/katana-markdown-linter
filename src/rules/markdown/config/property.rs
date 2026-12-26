use super::error::ConfigErrorKind;
use crate::rules::markdown::{RuleProperty, RulePropertyType};
use serde_json::Value;
use std::collections::HashMap;

pub(crate) const ENABLED_RULE_PROPERTY: RuleProperty = RuleProperty {
    key: "enabled",
    prop_type: RulePropertyType::Boolean,
    description: "Enable or disable the rule.",
    default_value: "true",
};

pub(super) fn validate_property_value(
    property: &RuleProperty,
    value: &Value,
) -> Option<ConfigErrorKind> {
    match property.prop_type {
        RulePropertyType::Boolean => expected_type(value.is_boolean(), "boolean", value),
        RulePropertyType::Number => {
            expected_type(valid_count(value), "non-negative integer", value)
        }
        RulePropertyType::NumberOrNumberArray => expected_type(
            valid_count(value)
                || value
                    .as_array()
                    .map(|items| items.iter().all(valid_count))
                    .unwrap_or(false),
            "number or number array",
            value,
        ),
        RulePropertyType::String => validate_string(property.key, value),
        RulePropertyType::StringArray => expected_type(
            (property.accepts_null() && value.is_null())
                || value
                    .as_array()
                    .map(|items| items.iter().all(Value::is_string))
                    .unwrap_or(false),
            "string array",
            value,
        ),
        RulePropertyType::Enum(options) => validate_enum_value(options, value),
    }
}

pub(super) fn resolve_rule_key<'a>(
    rule_id: &str,
    rule_map: &'a HashMap<&'static str, crate::rules::markdown::OfficialRuleMeta>,
) -> Option<(&'static str, &'a crate::rules::markdown::OfficialRuleMeta)> {
    if let Some(meta) = rule_map.get(rule_id) {
        return Some((meta.code, meta));
    }
    rule_map
        .values()
        .find(|meta| meta.aliases.contains(&rule_id))
        .map(|meta| (meta.code, meta))
}

pub(super) fn value_kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn expected_type(valid: bool, expected: &'static str, value: &Value) -> Option<ConfigErrorKind> {
    if valid {
        return None;
    }
    Some(ConfigErrorKind::InvalidType {
        expected,
        actual: value_kind(value),
    })
}

fn validate_enum_value(options: &'static [&'static str], value: &Value) -> Option<ConfigErrorKind> {
    let Some(actual) = value.as_str() else {
        return Some(ConfigErrorKind::InvalidType {
            expected: "string",
            actual: value_kind(value),
        });
    };
    if options.contains(&actual) {
        return None;
    }
    Some(ConfigErrorKind::InvalidEnumValue {
        allowed: options.to_vec(),
        actual: actual.to_string(),
    })
}

fn valid_count(value: &Value) -> bool {
    value.as_u64().is_some_and(|n| usize::try_from(n).is_ok())
}

fn validate_string(key: &str, value: &Value) -> Option<ConfigErrorKind> {
    if key != "ignored_pattern" || !value.is_string() {
        return expected_type(value.is_string(), "string", value);
    }
    let pattern = value.as_str()?;
    regex::Regex::new(pattern)
        .err()
        .map(|_| ConfigErrorKind::InvalidType {
            expected: "valid regular expression",
            actual: "invalid regular expression",
        })
}
