use super::args::Cli;
use glob::glob;
use ignore::{WalkBuilder, WalkState};
use std::env;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

mod filter;
use filter::filter_paths;

const MAX_DIRECTORY_WALK_THREADS: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum InputExpandError {
    Filesystem(String),
    Glob(String),
}

impl From<String> for InputExpandError {
    fn from(value: String) -> Self {
        Self::Filesystem(value)
    }
}

pub(super) fn expand_inputs(cli: &Cli) -> Result<Vec<PathBuf>, InputExpandError> {
    let inputs = &cli.inputs;
    if inputs.is_empty() {
        return filter_paths(
            markdown_files_in_dir(
                &env::current_dir().map_err(|err| InputExpandError::Filesystem(err.to_string()))?,
                cli.respect_gitignore,
                cli.include_reserved,
            )
            .map_err(InputExpandError::Filesystem)?,
            cli,
            false,
        );
    }

    let mut paths = Vec::new();
    for input in inputs {
        collect_input_path(&mut paths, input)?;
    }

    let mut expanded = expand_directories(paths, cli)?;
    expanded.sort();
    expanded.dedup();
    filter_paths(expanded, cli, true)
}

fn expand_directories(paths: Vec<PathBuf>, cli: &Cli) -> Result<Vec<PathBuf>, InputExpandError> {
    let mut expanded = Vec::new();
    for path in paths {
        if path.is_dir() {
            let respect_gitignore = cli.respect_gitignore && !cli.include_ignored;
            expanded.extend(
                markdown_files_in_dir(&path, respect_gitignore, cli.include_reserved)
                    .map_err(InputExpandError::Filesystem)?,
            );
        } else {
            expanded.push(path);
        }
    }
    Ok(expanded)
}

fn has_glob_chars(input: &str) -> bool {
    input.contains('*') || input.contains('?') || input.contains('[')
}

fn collect_input_path(paths: &mut Vec<PathBuf>, input: &str) -> Result<(), InputExpandError> {
    if has_glob_chars(input) {
        return collect_glob_paths(paths, input);
    }
    paths.push(PathBuf::from(input));
    Ok(())
}

fn collect_glob_paths(paths: &mut Vec<PathBuf>, input: &str) -> Result<(), InputExpandError> {
    for entry in glob(input).map_err(|err| InputExpandError::Glob(err.to_string()))? {
        let path = entry.map_err(|err| InputExpandError::Glob(err.to_string()))?;
        paths.push(path);
    }
    Ok(())
}

fn markdown_files_in_dir(
    dir: &Path,
    respect_gitignore: bool,
    include_reserved: bool,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    collect_markdown_files(dir, &mut paths, respect_gitignore, include_reserved)?;
    paths.sort();
    Ok(paths)
}

fn collect_markdown_files(
    dir: &Path,
    paths: &mut Vec<PathBuf>,
    respect_gitignore: bool,
    include_reserved: bool,
) -> Result<(), String> {
    let (tx, rx) = mpsc::channel();
    let walker = directory_walker(dir, respect_gitignore, include_reserved);
    walker.run(|| {
        let tx = tx.clone();
        Box::new(move |entry| {
            match entry {
                Ok(entry) => {
                    let path = entry.into_path();
                    if path.is_file() && is_markdown_file(&path) {
                        let _ = tx.send(Ok(path));
                    }
                }
                Err(err) => {
                    let _ = tx.send(Err(err.to_string()));
                }
            }
            WalkState::Continue
        })
    });
    drop(tx);
    for result in rx {
        match result {
            Ok(path) => paths.push(path),
            Err(err) => return Err(format!("{}: {err}", dir.display())),
        }
    }
    Ok(())
}

fn directory_walker(
    dir: &Path,
    respect_gitignore: bool,
    include_reserved: bool,
) -> ignore::WalkParallel {
    let mut builder = WalkBuilder::new(dir);
    builder
        .hidden(false)
        .parents(true)
        .ignore(respect_gitignore)
        .git_ignore(respect_gitignore)
        .git_global(respect_gitignore)
        .git_exclude(respect_gitignore)
        .threads(
            std::thread::available_parallelism()
                .map_or(1, |count| count.get())
                .min(MAX_DIRECTORY_WALK_THREADS),
        )
        .require_git(false);
    if !include_reserved {
        builder.filter_entry(|entry| !is_reserved_directory(entry.path()));
    }
    builder.build_parallel()
}

fn is_markdown_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            let extension = extension.to_ascii_lowercase();
            extension == "md" || extension == "markdown"
        })
        .unwrap_or(false)
}

fn is_reserved_directory(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_reserved_directory_name)
}

fn is_reserved_directory_name(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | ".hg"
            | ".svn"
            | ".cache"
            | ".next"
            | ".turbo"
            | "node_modules"
            | "bower_components"
            | "target"
            | "dist"
            | "build"
            | "coverage"
            | "out"
    )
}

#[cfg(test)]
mod tests;
