#![cfg(windows)]
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

// The real program over real pipes: what comes out is the protocol and nothing else, and it ends
// when its client goes away.
#[test]
fn the_program_serves_mcp_over_its_pipes_without_opening_a_window() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tcursor-scaffold"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let meta = json!({"_meta": {
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
    }});
    let mut call = meta.clone();
    call["name"] = "read_edit".into();
    call["arguments"] = json!({"draft": "draft-7"});
    let mut input = child.stdin.take().unwrap();
    for (id, method, params) in [
        (1, "server/discover", &meta),
        (2, "tools/list", &meta),
        (3, "tools/call", &call),
    ] {
        let m = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(input, "{m}").unwrap();
    }
    drop(input);
    let began = Instant::now();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert!(began.elapsed() < Duration::from_secs(20));
    let text = String::from_utf8(out.stdout).unwrap();
    let answers: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).expect("only the protocol"))
        .collect();
    assert_eq!(answers.len(), 3);
    assert_eq!(answers[0]["result"]["capabilities"], json!({"tools": {}}));
    let tools = answers[1]["result"]["tools"].as_array().unwrap();
    for name in ["look_at_screen", "see"] {
        assert!(tools.iter().any(|t| t["name"] == name), "{name}");
    }
    assert_eq!(answers[2]["result"]["isError"], true);
}
