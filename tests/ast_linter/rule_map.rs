use super::*;

#[test]
fn ast_linter_readme_rule_map_matches_public_catalog() {
    let readme = read_workspace_file("README.md");
    let mut violations = Vec::new();

    if !readme.contains("## Rule Map") {
        violations.push("README.md: missing `## Rule Map`".to_string());
    }
    if !readme.contains("| Rule | Check | Fix (safe) | Fix (unsafe) |") {
        violations.push("README.md: missing rule map state columns".to_string());
    }

    let fixture_matrix = rule_fixture_matrix();
    let rules = fixture_matrix["rules"]
        .as_array()
        .expect("fixture matrix rules should be an array");

    let active_rules = katana_markdown_linter::RuleCatalogService::available_rules();
    let active_rule_ids = active_rules
        .iter()
        .map(|rule| rule.id.as_str())
        .collect::<BTreeSet<_>>();

    for rule in &active_rules {
        let safe_fix = rule_map_safe_fix_status(rules, rule.id.as_str());
        let unsafe_fix = rule_map_unsafe_fix_status(rules, rule.id.as_str());
        let row = format!(
            "| `{}` | Implemented | {} | {} |",
            rule.id, safe_fix, unsafe_fix
        );
        if !readme.contains(&row) {
            violations.push(format!("README.md: missing rule map row `{row}`"));
        }
    }

    let max_rule_number = active_rule_ids
        .iter()
        .map(|rule_id| {
            rule_id
                .strip_prefix("MD")
                .expect("rule ID prefix")
                .parse::<u16>()
                .expect("numeric rule ID")
        })
        .max()
        .expect("active rules should contain MD-prefixed rule IDs");
    for number in 1..=max_rule_number {
        let rule_id = format!("MD{number:03}");
        if active_rule_ids.contains(rule_id.as_str()) {
            continue;
        }
        let row = format!("| `{rule_id}` | Deleted | - | - |");
        if !readme.contains(&row) {
            violations.push(format!("README.md: missing deleted rule gap row `{row}`"));
        }
    }

    assert_no_violations("readme-rule-map", violations);
}

fn rule_map_safe_fix_status(rules: &[Value], rule_id: &str) -> &'static str {
    let has_safe_fix = rules
        .iter()
        .find(|entry| entry["rule_id"].as_str() == Some(rule_id))
        .and_then(|entry| entry["fix"].as_array())
        .is_some_and(|fixes| !fixes.is_empty());

    if rule_id == "MD056" {
        "Implemented (pads short rows; overflow rows remain diagnostic-only)"
    } else if has_safe_fix {
        "Implemented subset"
    } else {
        "Diagnostic only"
    }
}

fn rule_map_unsafe_fix_status(rules: &[Value], rule_id: &str) -> &'static str {
    let has_unsafe_fix = rules
        .iter()
        .find(|entry| entry["rule_id"].as_str() == Some(rule_id))
        .and_then(|entry| entry.get("unsafe_fix"))
        .and_then(Value::as_array)
        .is_some_and(|fixes| !fixes.is_empty());

    let has_safe_fix = rules
        .iter()
        .find(|entry| entry["rule_id"].as_str() == Some(rule_id))
        .and_then(|entry| entry["fix"].as_array())
        .is_some_and(|fixes| !fixes.is_empty());

    if has_unsafe_fix {
        "Implemented subset"
    } else if has_safe_fix {
        "Not applicable"
    } else if has_manual_required_reason(rules, rule_id) {
        "Manual intent required"
    } else {
        "Needs triage"
    }
}

fn has_manual_required_reason(rules: &[Value], rule_id: &str) -> bool {
    rules
        .iter()
        .find(|entry| entry["rule_id"].as_str() == Some(rule_id))
        .and_then(|entry| entry["manual_required"].as_array())
        .is_some_and(|reasons| !reasons.is_empty())
}
