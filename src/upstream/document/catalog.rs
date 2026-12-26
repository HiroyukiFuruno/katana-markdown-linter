use std::fs;
use std::path::{Path, PathBuf};

const RULE_NUMBER_DIGITS: usize = 3;

pub(super) fn load_documents<T>(
    dir: &Path,
    parse: impl Fn(PathBuf, &str) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let mut documents = Vec::new();
    let io_error = |err| format!("{}: {err}", dir.display());
    for entry in fs::read_dir(dir).map_err(io_error)? {
        let path = entry.map_err(io_error)?.path();
        if !is_rule_doc(&path) {
            continue;
        }
        let source =
            fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        let document =
            parse(path.clone(), &source).map_err(|err| format!("{}: {err}", path.display()))?;
        documents.push(document);
    }
    Ok(documents)
}

fn is_rule_doc(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let number = name
        .strip_prefix("md")
        .and_then(|stem| stem.strip_suffix(".md"));
    number.is_some_and(|n| n.len() == RULE_NUMBER_DIGITS && n.bytes().all(|ch| ch.is_ascii_digit()))
}
