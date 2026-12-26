use serde_json::Value;
use std::fs::File;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static LSP_INPUT_COUNTER: AtomicU64 = AtomicU64::new(0);

fn document_requests(uri: &str, source: &str, requests: &[(&str, Value)]) -> Vec<Value> {
    use serde_json::json;

    let mut input = frame(request(1, "initialize", json!({ "capabilities": {} })));
    input.push_str(&frame(notification(
        "textDocument/didOpen",
        json!({ "textDocument": { "uri": uri, "languageId": "markdown", "version": 1, "text": source } }),
    )));
    for (index, (method, params)) in requests.iter().enumerate() {
        let mut params = params.clone();
        params["textDocument"] = json!({ "uri": uri });
        input.push_str(&frame(request(index as i64 + 2, method, params)));
    }
    input.push_str(&frame(request(
        requests.len() as i64 + 2,
        "shutdown",
        Value::Null,
    )));
    input.push_str(&frame(notification("exit", Value::Null)));
    let output = run_lsp(&input);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    decode_messages(&output.stdout)
}

fn apply_client_edit(source: &str, edit: &Value) -> String {
    let mut units: Vec<_> = source.encode_utf16().collect();
    let offset = |position: &Value| {
        let line = position["line"].as_u64().unwrap() as usize;
        let column = position["character"].as_u64().unwrap() as usize;
        let cr = u16::from(b'\r');
        let lf = u16::from(b'\n');
        let line_end = |start| {
            units[start..]
                .iter()
                .position(|&unit| unit == cr || unit == lf)
                .map_or(units.len(), |length| start + length)
        };
        let mut start = 0;
        for _ in 0..line {
            let end = line_end(start);
            let ending = units.get(end).expect("LSP line must exist");
            start = end + 1 + usize::from(*ending == cr && units.get(end + 1) == Some(&lf));
        }
        assert!(column <= line_end(start) - start);
        start + column
    };
    let start = offset(&edit["range"]["start"]);
    let end = offset(&edit["range"]["end"]);
    units.splice(start..end, edit["newText"].as_str().unwrap().encode_utf16());
    String::from_utf16(&units).expect("edit must preserve valid UTF-16")
}

fn run_lsp(input: &str) -> std::process::Output {
    let input_id = LSP_INPUT_COUNTER.fetch_add(1, Ordering::Relaxed);
    let input_path = std::env::temp_dir().join(format!(
        "katana-markdown-linter-lsp-{}-{}-{}.input",
        std::process::id(),
        input_id,
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time should be monotonic")
            .as_nanos()
    ));
    std::fs::write(&input_path, input).expect("lsp input file should be written");

    let mut command = Command::new(env!("CARGO_BIN_EXE_kml"));
    command.arg("lsp");
    command.stdin(Stdio::from(
        File::open(&input_path).expect("lsp input file should open"),
    ));
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let output = command.output().expect("kml lsp should finish");
    let _ = std::fs::remove_file(input_path);
    output
}

fn request(id: i64, method: &str, params: Value) -> Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": method,
        "params": params
    })
}

fn notification(method: &str, params: Value) -> Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "method": method,
        "params": params
    })
}

fn frame(message: Value) -> String {
    let payload = serde_json::to_string(&message).expect("message should serialize");
    format!("Content-Length: {}\r\n\r\n{}", payload.len(), payload)
}

fn decode_messages(output: &[u8]) -> Vec<Value> {
    let mut rest = output;
    let mut messages = Vec::new();
    while !rest.is_empty() {
        let header_end = rest
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("header terminator should exist");
        let header = std::str::from_utf8(&rest[..header_end]).expect("header should be utf8");
        let length = header
            .lines()
            .find_map(|line| line.strip_prefix("Content-Length: "))
            .expect("content length should exist")
            .parse::<usize>()
            .expect("content length should be numeric");
        let payload_start = header_end + 4;
        let payload_end = payload_start + length;
        let payload = &rest[payload_start..payload_end];
        messages.push(serde_json::from_slice(payload).expect("payload should be json"));
        rest = &rest[payload_end..];
    }
    messages
}

fn response(messages: &[Value], id: i64) -> &Value {
    messages
        .iter()
        .find(|message| message["id"] == id)
        .expect("response should exist")
}

#[path = "cli_lsp_contract/edits.rs"]
mod edits;

#[path = "cli_lsp_contract/startup.rs"]
mod startup;

#[path = "cli_lsp_contract/settings.rs"]
mod settings;

#[path = "cli_lsp_contract/reconfiguration.rs"]
mod reconfiguration;

#[path = "cli_lsp_contract/invalid_settings.rs"]
mod invalid_settings;

#[path = "cli_lsp_contract/diagnostic_safety.rs"]
mod diagnostic_safety;

#[path = "cli_lsp_contract/input.rs"]
mod input;
