use serde_json::{json, Value};
use std::io::{BufRead, Write};

pub(crate) struct LspProtocol;

impl LspProtocol {
    pub(crate) fn read_message(reader: &mut impl BufRead) -> Result<Option<Value>, String> {
        let Some(length) = read_content_length(reader)? else {
            return Ok(None);
        };
        let mut payload = vec![0; length];
        reader
            .read_exact(&mut payload)
            .map_err(|err| format!("failed to read LSP payload: {err}"))?;
        serde_json::from_slice(&payload)
            .map(Some)
            .map_err(|err| format!("failed to parse LSP payload: {err}"))
    }

    pub(crate) fn write_message(writer: &mut impl Write, message: &Value) -> Result<(), String> {
        let payload = serde_json::to_vec(message).map_err(|err| err.to_string())?;
        write!(writer, "Content-Length: {}\r\n\r\n", payload.len())
            .map_err(|err| err.to_string())?;
        writer.write_all(&payload).map_err(|err| err.to_string())?;
        writer.flush().map_err(|err| err.to_string())
    }

    pub(crate) fn response(id: Value, result: Value) -> Value {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": result
        })
    }

    pub(crate) fn error_response(id: Value, code: i32, message: &str) -> Value {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": code,
                "message": message
            }
        })
    }

    pub(crate) fn notification(method: &str, params: Value) -> Value {
        json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params
        })
    }
}

fn read_content_length(reader: &mut impl BufRead) -> Result<Option<usize>, String> {
    let mut content_length = None;
    let mut started = false;
    loop {
        let mut line = String::new();
        let read = reader
            .read_line(&mut line)
            .map_err(|err| format!("failed to read LSP header: {err}"))?;
        if read == 0 {
            return if started {
                Err("incomplete LSP headers".to_string())
            } else {
                Ok(None)
            };
        }
        started = true;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            return content_length
                .map(Some)
                .ok_or_else(|| "missing Content-Length header".to_string());
        }

        if let Some(length) = header_length(line)? {
            if content_length.replace(length).is_some() {
                return Err("duplicate Content-Length".into());
            }
        }
    }
}

fn header_length(line: &str) -> Result<Option<usize>, String> {
    let (name, value) = line.split_once(':').ok_or("invalid LSP header")?;
    if !name.eq_ignore_ascii_case("Content-Length") {
        return Ok(None);
    }
    value
        .trim()
        .parse()
        .map(Some)
        .map_err(|err| format!("invalid Content-Length header: {err}"))
}
