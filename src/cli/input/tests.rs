use super::*;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn test_dir(name: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time should be available")
        .as_nanos();
    env::temp_dir().join(format!(
        "katana-markdown-linter-cli-{name}-{}-{nanos}",
        std::process::id()
    ))
}

fn canonical_paths(paths: &[std::path::PathBuf]) -> Vec<std::path::PathBuf> {
    paths.iter().map(canonical_path).collect()
}

fn canonical_path(path: impl AsRef<Path>) -> std::path::PathBuf {
    path.as_ref()
        .canonicalize()
        .expect("path should canonicalize")
}

#[test]
fn empty_input_discovers_markdown_files_from_current_dir() {
    let dir = test_dir("default-recursive-input");
    let nested = dir.join("docs");
    fs::create_dir_all(&nested).expect("test dir should be created");
    fs::write(dir.join("README.md"), "#Title\n").expect("markdown file should be written");
    fs::write(nested.join("guide.markdown"), "#Title\n").expect("markdown file should be written");
    fs::write(nested.join("ignored.txt"), "#Title\n").expect("text file should be written");

    let original_dir = env::current_dir().expect("current dir should be available");
    env::set_current_dir(&dir).expect("current dir should be changed");
    let files = expand_inputs(&Cli::default()).expect("empty input should expand from current dir");
    env::set_current_dir(original_dir).expect("current dir should be restored");

    assert_eq!(
        canonical_paths(&files),
        vec![
            canonical_path(dir.join("README.md")),
            canonical_path(dir.join("docs").join("guide.markdown"))
        ]
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn directory_input_discovers_markdown_files() {
    let dir = test_dir("directory-input");
    fs::create_dir_all(&dir).expect("test dir should be created");
    fs::write(dir.join("bad.md"), "#Title\n").expect("markdown file should be written");
    fs::write(dir.join("ignored.txt"), "#Title\n").expect("text file should be written");

    let files = expand_inputs(&Cli {
        inputs: vec![dir.display().to_string()],
        ..Cli::default()
    })
    .expect("input should expand");

    assert_eq!(files, vec![dir.join("bad.md")]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn directory_input_respects_gitignore() {
    let dir = test_dir("directory-gitignore");
    let ignored_dir = dir.join("ignored");
    fs::create_dir_all(&ignored_dir).expect("test dir should be created");
    fs::write(dir.join(".gitignore"), "ignored/\n").expect("gitignore should be written");
    fs::write(dir.join("kept.md"), "#Title\n").expect("markdown file should be written");
    fs::write(ignored_dir.join("skipped.md"), "#Title\n").expect("markdown file should be written");

    let files = expand_inputs(&Cli {
        inputs: vec![dir.display().to_string()],
        ..Cli::default()
    })
    .expect("input should expand");

    assert_eq!(files, vec![dir.join("kept.md")]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn no_ignore_discovers_gitignored_markdown_files() {
    let dir = test_dir("directory-no-ignore");
    let ignored_dir = dir.join("ignored");
    fs::create_dir_all(&ignored_dir).expect("test dir should be created");
    fs::write(dir.join(".gitignore"), "ignored/\n").expect("gitignore should be written");
    fs::write(dir.join("kept.md"), "#Title\n").expect("markdown file should be written");
    fs::write(ignored_dir.join("skipped.md"), "#Title\n").expect("markdown file should be written");

    let files = expand_inputs(&Cli {
        inputs: vec![dir.display().to_string()],
        respect_gitignore: false,
        ..Cli::default()
    })
    .expect("input should expand");

    assert_eq!(files.len(), 2);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn force_exclude_applies_to_explicit_files() {
    let dir = test_dir("force-exclude");
    fs::create_dir_all(&dir).expect("test dir should be created");
    let file = dir.join("skip.md");
    fs::write(&file, "#Title\n").expect("markdown file should be written");

    let files = expand_inputs(&Cli {
        inputs: vec![file.display().to_string()],
        exclude: vec!["**/skip.md".to_string()],
        force_exclude: true,
        ..Cli::default()
    })
    .expect("input should expand");

    assert!(files.is_empty());
    let _ = fs::remove_dir_all(dir);
}
