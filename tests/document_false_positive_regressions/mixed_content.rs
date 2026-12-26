use super::*;

#[test]
fn mixed_markdown_document_does_not_trigger_context_false_positives() {
    let mut options = only_rules(CONTEXT_SENSITIVE_RULES);
    options
        .rules
        .get_mut("MD054")
        .expect("MD054 is enabled")
        .properties
        .insert("collapsed".to_string(), "false".to_string());

    let content = concat!(
        r###"# KatanA rendering fixtures

This document mixes common authoring patterns that should be parsed by context.

<p align="center">
  <a href="sample_diagrams.md">English</a> | 日本語
  <a href="#"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <a href="#"><img src="https://img.shields.io/badge/CI-passing-brightgreen.svg" alt="CI"></a>
</p>

See [Normal link](https://github.com) and [Email link](mailto:test@example.com).
See [nested [text]](https://example.com/path?q=1 "title") and ![badge][badge-image].
The [reference text][normal] and ![image alt][image-target] are full reference forms.

`https://github.com` and `$echo hi` are inline code examples.
`[ link ](https://github.com)` is also inline code.
``[link](https://github.com)`` is a longer inline code span.
`(Example)[https://github.com]` is inline code, not a reversed link.
`*one* and _two_` plus `**one** and __two__` are inline code examples.
`* spaced *` and ``__ spaced __`` stay inline code examples.

$$ \sum {k=1}^{n} k = \frac{n(n+1)}{2} $$

---

1. First item
2. Second item
   1. Nested 2-1
   2. Nested 2-2
3. Third item

| Name | Value |
| --- | --- |
| Mermaid | Enabled |

````markdown
```mermaid
graph TD
    A[Start] --> B{Decision}
    B -->|Yes| C[Path A]
    B -->|No| D[Path B]
```

$echo hi
https://example.com
[ link ](https://example.com)
(Example)[https://example.com]
[ref][]
[ref]: https://example.com
[ref]: https://example.org
*one* and _two_
**one** and __two__
| looks | like |
| --- | --- |
````

~~~mermaid
graph TD
    A[Start] --> B{Decision}
    B -->|Yes| C[Path A]
    B -->|No| D[Path B]
~~~

[normal]: https://github.com
[badge-image]: <https://img.shields.io/badge/example-passing-green.svg> "Badge"
[image-target]: <https://example.com/image.png> "Image"
"###,
        "```\n",
        "code keeps trailing spaces  \n",
        "```\n",
        "~~~\n",
        "tilde code keeps trailing spaces  \n",
        "~~~\n",
    );

    let diagnostics = MarkdownLinter::lint(content, &options).expect("lint should run");
    let reported = diagnostics
        .iter()
        .map(|diagnostic| {
            format!(
                "{}@{}:{}",
                diagnostic.rule_id, diagnostic.line, diagnostic.column
            )
        })
        .collect::<Vec<_>>();

    assert!(reported.is_empty(), "unexpected diagnostics: {reported:?}");
}
