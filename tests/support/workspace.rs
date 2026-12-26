use std::path::Path;

pub struct TestDir(tempfile::TempDir);

impl TestDir {
    pub fn new(label: &str) -> Self {
        let temp = tempfile::Builder::new()
            .prefix(&format!("kml-{label}-"))
            .tempdir()
            .expect("create isolated test workspace");
        Self(temp)
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }
}
