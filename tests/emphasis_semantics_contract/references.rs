use super::*;
#[test]
fn implicit_reference_emphasis_is_not_safely_rewritten() {
    for (rule_id, source, destination) in [
        (
            "MD049",
            "[*foo*] [*foo*][] ![*foo*] ![*foo*][]\n\n[*foo*]: /reference\n",
            "/reference",
        ),
        (
            "MD050",
            "[**foo**] [**foo**][] ![**foo**] ![**foo**][]\n\n[**foo**]: /reference-strong\n",
            "/reference-strong",
        ),
    ] {
        let options = style_options(rule_id);
        let diagnostics = MarkdownLinter::lint(source, &options).expect("lint should run");
        assert_eq!(
            diagnostics
                .iter()
                .filter(|item| item.rule_id == rule_id)
                .count(),
            4
        );
        for diagnostic in diagnostics.iter().filter(|item| item.rule_id == rule_id) {
            if let Some(fix) = &diagnostic.fix {
                assert_ne!(
                    fix.safety,
                    FixSafety::Safe,
                    "{rule_id} must not offer a safe fix that changes an implicit reference label"
                );
            }
        }
        let fixed = MarkdownLinter::fix(source, &options).expect("fix should run");
        assert_eq!(
            fixed.content, source,
            "{rule_id} must preserve shortcut/collapsed links and images"
        );
        assert_eq!(
            destinations(source),
            vec![
                (false, destination.to_string()),
                (false, destination.to_string()),
                (true, destination.to_string()),
                (true, destination.to_string()),
            ],
            "all four implicit link/image references should resolve in the source"
        );
        assert_eq!(destinations(&fixed.content), destinations(source));
    }
}

#[test]
fn explicit_reference_and_inline_emphasis_changes_preserve_link_meaning() {
    for (rule_id, source, expected) in [
        (
            "MD049",
            "[*foo*][id] and [*bar*](/inline)\n\n[id]: /reference\n",
            "[_foo_][id] and [_bar_](/inline)\n\n[id]: /reference\n",
        ),
        (
            "MD050",
            "[**foo**][id] and [**bar**](/inline)\n\n[id]: /reference\n",
            "[__foo__][id] and [__bar__](/inline)\n\n[id]: /reference\n",
        ),
        (
            "MD049",
            "![*alt*][id] and ![*alt*](/image-inline)\n\n[id]: /image-reference\n",
            "![_alt_][id] and ![_alt_](/image-inline)\n\n[id]: /image-reference\n",
        ),
        (
            "MD050",
            "![**alt**][id] and ![**alt**](/image-inline)\n\n[id]: /image-reference\n",
            "![__alt__][id] and ![__alt__](/image-inline)\n\n[id]: /image-reference\n",
        ),
    ] {
        let fixed = MarkdownLinter::fix(source, &style_options(rule_id)).expect("fix should run");
        assert_eq!(
            fixed.content, expected,
            "{rule_id} should fix explicit and inline links"
        );
        assert_eq!(destinations(source), destinations(expected));
        assert_eq!(events(source), events(expected));
    }
}

fn style_options(rule_id: &str) -> LintOptions {
    let raw = if rule_id == "MD049" {
        json!({
            "default": false,
            "MD049": { "enabled": true, "style": "underscore" }
        })
    } else {
        json!({
            "default": false,
            "MD050": { "enabled": true, "style": "underscore" }
        })
    };
    MarkdownLintConfig { raw }.to_lint_options()
}

fn destinations(source: &str) -> Vec<(bool, String)> {
    Parser::new(source)
        .filter_map(|event| match event {
            Event::Start(Tag::Link { dest_url, .. }) => Some((false, dest_url.to_string())),
            Event::Start(Tag::Image { dest_url, .. }) => Some((true, dest_url.to_string())),
            _ => None,
        })
        .collect()
}

fn events(source: &str) -> Vec<String> {
    Parser::new(source)
        .map(|event| format!("{event:?}"))
        .collect()
}

#[test]
fn style_changes_must_not_create_previously_unresolved_reference_bindings() {
    for (rule, source) in [
        ("MD049", "[*foo*]\n\n[_foo_]: /new-link\n"),
        ("MD050", "[**foo**]\n\n[__foo__]: /new-link\n"),
    ] {
        let fixed = MarkdownLinter::fix(source, &style_options(rule)).expect("fix should run");
        assert_eq!(fixed.content, source);
        assert!(destinations(source).is_empty());
        assert!(destinations(&fixed.content).is_empty());
    }
}
