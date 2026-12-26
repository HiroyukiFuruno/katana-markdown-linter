use super::*;

#[test]
fn ast_linter_test_sources_do_not_contain_lazy_macros() {
    let root = workspace_root();
    let violations = scan_rust_sources(&[root.join("tests")], |path, line_idx, line| {
        let path_normalized = path.to_string_lossy().replace('\\', "/");
        if path_normalized.ends_with("tests/ast_linter.rs")
            || path_normalized.contains("tests/ast_linter/")
        {
            return None;
        }
        let banned = ["todo!(", "unimplemented!(", "dbg!("];
        banned
            .iter()
            .find(|token| line.contains(**token))
            .map(|token| {
                format!(
                    "{}:{}: remove lazy macro `{}` and implement the behavior",
                    path.display(),
                    line_idx + 1,
                    token.trim_end_matches('(')
                )
            })
    });

    assert_no_violations("test-lazy-macros", violations);
}

#[test]
fn ast_linter_parses_rule_doc_fixture() {
    let document = katana_markdown_linter::upstream::UpstreamDocumentService::parse_rule_document(
        r#"# `MD001` - Heading levels should only increment by one level at a time

Tags: `headings`

Aliases: `heading-increment`

Parameters:

- `front_matter_title`: RegExp for matching title in front matter (`string`,
  default `^\s*title\s*[:=]`)
"#,
    )
    .expect("fixture should parse");

    assert_eq!(document.id, "MD001");
    assert_eq!(document.name, "heading-increment");
    assert_eq!(document.properties[0].key, "front_matter_title");
}

#[test]
fn ast_linter_kal_dependency_is_declared() {
    let manifest = read_workspace_file("Cargo.toml");
    let dev_dependencies = manifest
        .split("[dev-dependencies]")
        .nth(1)
        .and_then(|section| section.split("\n[").next())
        .unwrap_or_default();
    let violations = [
        (
            dev_dependencies
                .lines()
                .any(|line| line.trim_start().starts_with("katana-ast-lint =")),
            "Cargo.toml: declare katana-ast-lint in dev-dependencies",
        ),
        (
            manifest.contains("edition = \"2021\""),
            "Cargo.toml: keep this crate edition unchanged while adopting KAL",
        ),
    ]
    .into_iter()
    .filter_map(|(ok, message)| (!ok).then_some(message.to_string()))
    .collect();

    assert_no_violations("kal-dependency", violations);
}

#[test]
fn ast_linter_uses_kal_standard_runner_with_i18n_opt_in() {
    let config = read_workspace_json("kal.json");
    let violations = [
        (
            config["rules"]["i18n"]["enabled"] == Value::Bool(true),
            "kal.json: this repository has an i18n surface, so enable KAL i18n explicitly",
        ),
        (
            !config.to_string().contains("\"enabled\":false"),
            "kal.json: do not disable KAL rules to pass the gate",
        ),
        (
            config["rules"]
                .as_object()
                .is_some_and(|rules| rules.keys().all(|rule| rule == "i18n")),
            "kal.json: keep repository-specific opt-in narrow; do not turn this into a local rule profile",
        ),
    ]
    .into_iter()
    .filter_map(|(ok, message)| (!ok).then_some(message.to_string()))
    .collect();

    assert_no_violations("kal-i18n-opt-in", violations);
}

#[test]
fn ast_linter_kal_replaces_source_lazy_macro_scan() {
    let ast_linter = read_workspace_file("tests/ast_linter.rs");
    let violations = [
        (
            ast_linter.contains("katana_ast_lint::KatanaAstLint::from_workspace().assert_clean();"),
            "tests/ast_linter.rs: use the KAL one-line repository runner",
        ),
        (
            !ast_linter.contains("[root.join(\"src\"), root.join(\"tests\"), root.join(\"build.rs\")]"),
            "tests/ast_linter.rs: remove the old source/build.rs lazy macro scan now covered by KAL",
        ),
    ]
    .into_iter()
    .filter_map(|(ok, message)| (!ok).then_some(message.to_string()))
    .collect();

    assert_no_violations("kal-source-lazy-scan-migration", violations);
}

#[test]
fn ast_linter_cli_directory_walk_uses_parallel_ignore_walker() {
    let required: &[&str] = &[
        "use ignore::{WalkBuilder, WalkState};",
        "WalkBuilder::new(dir)",
        ".build_parallel()",
        ".require_git(false)",
    ];
    let mut found = BTreeSet::new();
    sources::inspect_rust(&workspace_root().join("src"), &mut |path, source| {
        if path.to_string_lossy().replace('\\', "/").contains("/cli") {
            found.extend(
                required
                    .iter()
                    .copied()
                    .filter(|token| source.contains(*token)),
            );
        }
    });
    let violations = required
        .iter()
        .filter(|token| !found.contains(**token))
        .map(|token| format!("src/cli*: missing `{token}`"))
        .collect();

    assert_no_violations("cli-parallel-walker", violations);
}
