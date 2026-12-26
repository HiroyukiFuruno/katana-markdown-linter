use katana_markdown_linter::{
    FormatOptions, MarkdownFormatter, MarkdownLintConfig, MarkdownLinter,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
#[path = "quality_matrix_contract/cli.rs"]
mod cli;
#[path = "quality_matrix_contract/library.rs"]
mod library;

#[derive(Deserialize)]
struct Matrix {
    cases: Vec<MatrixCase>,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
enum MatrixMode {
    Formatter,
    StyleOnly,
    Fix,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum LineEnding {
    #[default]
    Lf,
    Crlf,
}

#[derive(Deserialize)]
struct MatrixCase {
    id: String,
    mode: MatrixMode,
    config: String,
    input: String,
    answer: String,
    #[serde(default)]
    remaining_diagnostics: BTreeMap<String, usize>,
    #[serde(default)]
    line_ending: LineEnding,
}

#[test]
fn quality_matrix_matches_independent_answers_across_library_file_and_stdin() {
    let root = workspace_root().join("tests/fixtures/quality-matrix");
    let matrix: Matrix = serde_json::from_slice(
        &fs::read(root.join("matrix.json")).expect("quality matrix should be readable"),
    )
    .expect("quality matrix should parse");

    let modes = matrix
        .cases
        .iter()
        .map(|case| case.mode)
        .collect::<HashSet<_>>();
    assert_eq!(
        modes,
        HashSet::from([
            MatrixMode::Formatter,
            MatrixMode::StyleOnly,
            MatrixMode::Fix
        ])
    );
    let ids = matrix
        .cases
        .iter()
        .map(|case| case.id.as_str())
        .collect::<HashSet<_>>();
    assert_eq!(ids.len(), matrix.cases.len(), "matrix IDs must be unique");
    for required_id in [
        "md007-indent-four",
        "md007-disabled",
        "enabled-true-md049",
        "escaped-unicode-crlf-nesting",
        "flanking-literals-unicode-crlf",
        "md050-styleunderscore-nested-triple",
        "md049-md050-styleunderscore-nested-triple",
        "reference-style-preservation",
    ] {
        assert!(
            ids.contains(required_id),
            "missing required matrix case: {required_id}"
        );
    }

    for case in matrix.cases {
        verify_case(&root, &case);
    }
}

fn verify_case(root: &Path, case: &MatrixCase) {
    let input = fs::read(root.join(&case.input)).expect("matrix input should be readable");
    let expected = fs::read(root.join(&case.answer)).expect("matrix answer should be readable");
    for bytes in [&input, &expected] {
        match case.line_ending {
            LineEnding::Lf => assert!(!bytes.contains(&b'\r'), "{} must use LF", case.id),
            LineEnding::Crlf => {
                assert!(bytes.windows(2).any(|pair| pair == b"\r\n"));
                assert!(
                    bytes.iter().enumerate().all(|(index, byte)| {
                        *byte != b'\n' || (index > 0 && bytes[index - 1] == b'\r')
                    }),
                    "{} must use CRLF throughout",
                    case.id
                );
            }
        }
    }
    let config_path = root.join(&case.config);
    let raw_config: Value =
        serde_json::from_slice(&fs::read(&config_path).expect("matrix config should be readable"))
            .expect("matrix config should parse");
    let config = MarkdownLintConfig { raw: raw_config };
    let options = config.to_lint_options();

    cli::verify(case, &config_path, &input, &expected);
    library::verify_fixes(case, &input, &expected, &options);
    if case.mode == MatrixMode::Formatter {
        library::verify_format(case, &input, &expected, &options);
    }
    if case.mode == MatrixMode::StyleOnly {
        assert_ne!(
            input, expected,
            "{} style-only fixture must exercise an actual marker change",
            case.id
        );
        assert_eq!(
            parsed_events(&String::from_utf8(input).unwrap()),
            parsed_events(&String::from_utf8(expected).unwrap()),
            "{} style-only fix changed parsed Markdown meaning",
            case.id
        );
    }
}

fn parsed_events(source: &str) -> Vec<String> {
    pulldown_cmark::Parser::new(source)
        .map(|event| format!("{event:?}"))
        .collect()
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
