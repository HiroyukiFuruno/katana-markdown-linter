#[path = "src/upstream/document/catalog.rs"]
mod catalog;
#[path = "src/upstream/document/common.rs"]
mod common;
#[path = "build/meta_writer.rs"]
mod meta_writer;
#[path = "src/upstream/document/parameters.rs"]
mod parameters;
#[path = "build/rule_doc.rs"]
mod rule_doc;
#[path = "src/upstream/document/tokens.rs"]
mod tokens;

use std::env;
use std::fs;
use std::path::Path;

fn main() -> Result<(), String> {
    println!("cargo:rerun-if-changed=upstream_docs");
    let docs_dir = Path::new("upstream_docs");
    let mut rules =
        catalog::load_documents(docs_dir, |_, source| rule_doc::parse_rule_document(source))?;
    rules.sort_by(|a, b| a.id.cmp(&b.id));

    let out_dir = env::var("OUT_DIR").map_err(|err| format!("OUT_DIR: {err}"))?;
    let dest = Path::new(&out_dir).join("generated_meta.rs");
    fs::write(&dest, meta_writer::generated_meta(&rules))
        .map_err(|err| format!("{}: {err}", dest.display()))
}
