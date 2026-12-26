use super::parse;

#[test]
fn parses_rule_document_parameters() {
    let document = parse::parse_rule_document(
        r#"# `MD060` - Table column style

Tags: `table`

Aliases: `table-column-style`

Parameters:

- `aligned_delimiter`: Aligned delimiter columns (`boolean`, default `false`)
- `style`: Table column style (`string`, default `any`, values `aligned` /
  `any` / `compact` / `tight`)
"#,
    )
    .expect("document should parse");

    assert_eq!(document.id, "MD060");
    assert_eq!(document.name, "table-column-style");
    assert_eq!(document.tags, vec!["table"]);
    assert_eq!(document.properties.len(), 2);
    assert_eq!(
        document.properties[1].values,
        vec!["aligned", "any", "compact", "tight"]
    );
}

#[test]
fn parses_rule_document_fenced_examples() {
    let document = parse::parse_rule_document(
        r#"# `MD999` - Example rule

Tags: `test`

Aliases: `example-rule`

This is not a fixture.

```markdown
# Heading

text
```

```json
{ "MD999": false }
```
"#,
    )
    .expect("document should parse");

    assert_eq!(document.examples.len(), 2);
    assert_eq!(document.examples[0].language.as_deref(), Some("markdown"));
    assert_eq!(document.examples[0].content, "# Heading\n\ntext");
    assert_eq!(document.examples[1].language.as_deref(), Some("json"));
}

#[test]
fn tags_inside_parameters_preserve_adapter_behavior() {
    let source = "# `MD999` - Example\nParameters:\n- `one`: First (`boolean`)\nTags: `test`\n- `two`: Second (`number`)\n";
    let runtime = super::UpstreamDocumentService::parse_rule_document(source).unwrap();
    let build = super::common::parse_document(source, None, |property, _| property).unwrap();
    assert_eq!(runtime.tags, ["test"]);
    assert_eq!(runtime.properties.len(), 2);
    assert_eq!(build.properties.len(), 1);
}

#[test]
fn catalog_distinguishes_non_rules_from_broken_rule_documents() {
    use super::UpstreamDocumentService;
    use std::fs;

    let dir = tempfile::tempdir().unwrap();
    let docs = dir.path();
    fs::write(docs.join("CustomRules.md"), "not a rule").unwrap();
    fs::write(docs.join("md001.md"), "# `MD001` - Title\n").unwrap();
    let catalog = UpstreamDocumentService::load_catalog_from_dir(docs).unwrap();
    assert_eq!(catalog.rules.len(), 1);
    assert_eq!(catalog.rules[0].id, "MD001");
    fs::write(docs.join("md002.md"), "invalid markdown header").unwrap();
    let error = UpstreamDocumentService::load_catalog_from_dir(docs).unwrap_err();
    assert!(error.contains("md002.md") && error.contains("invalid rule header"));
    let missing = UpstreamDocumentService::load_catalog_from_dir(&docs.join("absent")).unwrap_err();
    assert!(missing.contains("absent"));
}
