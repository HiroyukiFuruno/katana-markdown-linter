use super::examples::parse_fenced_examples;
use super::types::{UpstreamCatalog, UpstreamRuleDocument, UpstreamRuleProperty};
use std::path::Path;

pub(super) fn parse_rule_document(source: &str) -> Result<UpstreamRuleDocument, String> {
    let mut tags = Vec::new();
    let parsed =
        super::common::parse_document(source, Some(&mut tags), |property, _description| {
            UpstreamRuleProperty {
                key: property.key,
                value_type: property.value_type,
                default_value: property.default_value,
                values: property.values,
            }
        })?;
    Ok(UpstreamRuleDocument {
        id: parsed.id,
        name: parsed.name,
        summary: parsed.summary,
        tags,
        aliases: parsed.aliases,
        properties: parsed.properties,
        examples: parse_fenced_examples(source),
        fixable: parsed.fixable.then_some(true),
        source_path: None,
    })
}

pub(super) fn load_catalog_from_dir(doc_dir: &Path) -> Result<UpstreamCatalog, String> {
    let mut rules = super::catalog::load_documents(doc_dir, |path, source| {
        let mut document = parse_rule_document(source)?;
        document.source_path = Some(path);
        Ok(document)
    })?;
    rules.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(UpstreamCatalog {
        source: "DavidAnson/markdownlint default branch".to_string(),
        rules,
    })
}
