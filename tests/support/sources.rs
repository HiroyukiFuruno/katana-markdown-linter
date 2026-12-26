use std::fs;
use std::path::Path;

pub fn inspect_rust(root: &Path, visit: &mut impl FnMut(&Path, &str)) {
    for entry in fs::read_dir(root).expect("source directory must be readable") {
        let entry = entry.expect("source entry must be readable");
        let path = entry.path();
        if entry.file_type().expect("source metadata").is_dir() {
            inspect_rust(&path, visit);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            visit(&path, &source);
        }
    }
}
