use super::jsonc::parse_config_text;
use super::types::MarkdownLintConfig;
use crate::Error;
use serde_json::{Map, Value};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;

impl MarkdownLintConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load(path: &Path) -> Result<Self, Error> {
        match fs::read_to_string(path) {
            Ok(raw) => Self::from_text(&raw),
            Err(err) if err.kind() == ErrorKind::NotFound && absent(path)? => Ok(Self::default()),
            Err(err) => Err(read_error(path, err)),
        }
    }

    /// Read an explicit or previously discovered file, including any I/O error.
    pub fn load_required(path: &Path) -> Result<Self, Error> {
        let raw = fs::read_to_string(path).map_err(|err| read_error(path, err))?;
        Self::from_text(&raw)
    }

    fn from_text(raw: &str) -> Result<Self, Error> {
        Ok(Self {
            raw: parse_config_text(raw)?,
        })
    }

    pub fn create_default_file(path: &Path) -> Result<Self, Error> {
        let mut file = match fs::File::create_new(path) {
            Ok(file) => file,
            Err(err) if err.kind() == ErrorKind::AlreadyExists => return Self::load_required(path),
            Err(err) => return Err(Error::new(format!("failed to create config: {err}"))),
        };
        let config = Self::default();
        serde_json::to_writer_pretty(&mut file, &config.raw)
            .map_err(|err| Error::new(format!("failed to write config: {err}")))?;
        file.flush()
            .map_err(|err| Error::new(format!("failed to flush config: {err}")))?;
        Ok(config)
    }

    pub fn save(&self, path: &Path) -> Result<(), Error> {
        let json_str = serde_json::to_string_pretty(&self.raw)
            .map_err(|err| Error::new(format!("failed to serialize config: {err}")))?;
        fs::write(path, json_str)
            .map_err(|err| Error::new(format!("failed to write config: {err}")))
    }

    pub fn create_default() -> Self {
        Self::default()
    }

    pub fn set_rule_enabled(&mut self, rule_id: &str, enabled: bool) {
        if let Some(obj) = self.raw.as_object_mut() {
            obj.insert(rule_id.to_string(), Value::Bool(enabled));
        }
    }

    pub fn set_rule_property(&mut self, rule_id: &str, prop_key: &str, value: Value) {
        if let Some(obj) = self.raw.as_object_mut() {
            ensure_rule_object(obj, rule_id);
            if let Some(rule_obj) = obj.get_mut(rule_id).and_then(|value| value.as_object_mut()) {
                rule_obj.insert(prop_key.to_string(), value);
            }
        }
    }

    pub fn get_rule_property(&self, rule_id: &str, prop_key: &str) -> Option<&Value> {
        self.raw
            .get(rule_id)
            .and_then(|value| value.as_object())
            .and_then(|obj| obj.get(prop_key))
    }
}

fn ensure_rule_object(obj: &mut Map<String, Value>, rule_id: &str) {
    if !obj.contains_key(rule_id) || !obj[rule_id].is_object() {
        obj.insert(rule_id.to_string(), Value::Object(Map::new()));
    }
}

fn read_error(path: &Path, error: std::io::Error) -> Error {
    Error::new(format!(
        "failed to read config: {}: {error}",
        path.display()
    ))
}

fn absent(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(true),
        Err(err) => Err(read_error(path, err)),
    }
}
