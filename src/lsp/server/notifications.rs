use super::config::{is_config_file, text_document_uri};
use super::LspServer;
use serde_json::Value;

impl LspServer {
    pub(super) fn handle_notification(
        &mut self,
        method: &str,
        params: Value,
    ) -> Result<Vec<Value>, String> {
        let result = match method {
            "initialized" => Ok(Vec::new()),
            "exit" => {
                self.exit_requested = true;
                Ok(Vec::new())
            }
            "textDocument/didOpen" => self.open_document(params),
            "textDocument/didChange" => self.change_document(params),
            "textDocument/didSave" => self.saved_document(params),
            "workspace/didChangeWatchedFiles" => self.watched_files_changed(params),
            _ => Ok(Vec::new()),
        };
        match result {
            Ok(events) => Ok(events),
            Err(message) => Ok(vec![super::LspProtocol::notification(
                "window/logMessage",
                serde_json::json!({"type":1, "message":format!("{method}: {message}")}),
            )]),
        }
    }

    fn open_document(&mut self, params: Value) -> Result<Vec<Value>, String> {
        let uri = required_uri(&params)?;
        let content = params["textDocument"]["text"]
            .as_str()
            .ok_or("missing document text")?;
        self.documents.insert(uri.to_string(), content.to_string());
        self.publish_diagnostics(uri)
    }

    fn change_document(&mut self, params: Value) -> Result<Vec<Value>, String> {
        let uri = required_uri(&params)?;
        let changes = params["contentChanges"]
            .as_array()
            .ok_or("missing content changes")?;
        let mut updated = None;
        for change in changes {
            if change.get("range").is_some() {
                return Err("full document sync requires complete text".into());
            }
            updated = Some(change["text"].as_str().ok_or("missing document text")?);
        }
        let text = updated.ok_or("empty content changes")?;
        self.documents.insert(uri.to_string(), text.to_string());
        self.publish_diagnostics(uri)
    }

    fn saved_document(&mut self, params: Value) -> Result<Vec<Value>, String> {
        let uri = required_uri(&params)?;
        if is_config_file(uri) {
            return self.re_diagnose_all();
        }

        self.publish_diagnostics(uri)
    }

    fn watched_files_changed(&mut self, params: Value) -> Result<Vec<Value>, String> {
        let changes = params["changes"].as_array().ok_or("missing file changes")?;
        let mut config_changed = false;
        for change in changes {
            let uri = change["uri"].as_str().ok_or("missing file URI")?;
            config_changed |= is_config_file(uri);
        }
        if config_changed {
            return self.re_diagnose_all();
        }

        Ok(Vec::new())
    }

    fn re_diagnose_all(&mut self) -> Result<Vec<Value>, String> {
        let mut notifications = Vec::new();
        let uris: Vec<String> = self.documents.keys().cloned().collect();
        for open_uri in uris {
            notifications.extend(self.publish_diagnostics(&open_uri)?);
        }
        Ok(notifications)
    }
}

fn required_uri(params: &Value) -> Result<&str, String> {
    text_document_uri(params)
        .filter(|uri| !uri.is_empty())
        .ok_or_else(|| "missing document URI".to_string())
}
