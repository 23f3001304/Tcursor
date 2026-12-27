use super::room::{tools, Room};
use crate::ai::director::tools::Reply;
use crate::export::preview::base64_encode;
use serde_json::{json, Value};

const VERSION: &str = "2026-07-28";
// The versions that began with a handshake. A client that speaks one of them is answered in it.
const OLDER: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_ABLE: &str = "io.modelcontextprotocol/clientCapabilities";
const META_SERVER: &str = "io.modelcontextprotocol/serverInfo";
// How long a client may remember the list of tools: it only changes with a new TCursor.
const REMEMBER_MS: u64 = 3_600_000;
const ABOUT: &str = "TCursor records the screen and edits recordings into product videos. Use these tools when the user wants a recording edited: a launch video, a tutorial, a short clip, or one tidied up. Start with list_recordings, then open_recording, which also gives you the guide to directing. Nothing changes in the user's project until they accept your plan in TCursor.";

struct Wrong {
    code: i32,
    message: String,
    data: Option<Value>,
}

fn wrong(code: i32, message: impl Into<String>) -> Wrong {
    Wrong {
        code,
        message: message.into(),
        data: None,
    }
}

fn server() -> Value {
    json!({"name": "tcursor", "title": "TCursor", "version": env!("CARGO_PKG_VERSION")})
}

// INVARIANT: today's protocol has no handshake. Every request says which version it speaks, and
// one that says nothing comes from an older client.
fn is_new(params: &Value) -> Result<bool, Wrong> {
    let meta = &params["_meta"];
    let Some(version) = meta[META_VERSION].as_str() else {
        return Ok(false);
    };
    if version != VERSION {
        let supported: Vec<&str> = std::iter::once(VERSION).chain(OLDER).collect();
        return Err(Wrong {
            data: Some(json!({"supported": supported, "requested": version})),
            ..wrong(-32022, "Unsupported protocol version")
        });
    }
    if !meta[META_ABLE].is_object() {
        return Err(wrong(-32602, format!("Missing _meta field {META_ABLE}")));
    }
    Ok(true)
}

fn told(r: Reply) -> Value {
    let mut content = vec![json!({"type": "text", "text": r.text})];
    content.extend(
        r.pictures.iter().map(
            |jpg| json!({"type": "image", "data": base64_encode(jpg), "mimeType": "image/jpeg"}),
        ),
    );
    json!({"content": content, "isError": r.error})
}

fn hello(params: &Value) -> Value {
    let asked = params["protocolVersion"].as_str().unwrap_or_default();
    let version = OLDER.iter().find(|v| **v == asked).unwrap_or(&OLDER[0]);
    json!({
        "protocolVersion": version, "capabilities": {"tools": {}}, "serverInfo": server(),
        "instructions": ABOUT,
    })
}

fn result(method: &str, params: &Value, room: &mut Room) -> Result<Value, Wrong> {
    let new = is_new(params)?;
    let mut out = match method {
        "initialize" if !new => return Ok(hello(params)),
        "ping" if !new => return Ok(json!({})),
        "server/discover" => json!({
            "supportedVersions": [VERSION], "capabilities": {"tools": {}}, "instructions": ABOUT,
            "ttlMs": REMEMBER_MS, "cacheScope": "public",
        }),
        "tools/list" if new => {
            json!({"tools": tools(), "ttlMs": REMEMBER_MS, "cacheScope": "public"})
        }
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            let reply = room.call(name, &params["arguments"]);
            told(reply.ok_or_else(|| wrong(-32602, format!("Unknown tool: {name}")))?)
        }
        _ => return Err(wrong(-32601, format!("Unknown method: {method}"))),
    };
    if new || method == "server/discover" {
        out["resultType"] = "complete".into();
        out["_meta"] = json!({META_SERVER: server()});
    }
    Ok(out)
}

// The answer to one line, or `None` for a message that wants none.
pub fn answer(line: &str, room: &mut Room) -> Option<String> {
    let Ok(message) = serde_json::from_str::<Value>(line) else {
        return Some(refuse(&Value::Null, wrong(-32700, "This is not JSON")));
    };
    let id = &message["id"];
    let Some(method) = message["method"].as_str() else {
        let ours = message.get("result").is_some() || message.get("error").is_some();
        return (!ours).then(|| refuse(id, wrong(-32600, "This is not a request")));
    };
    if message.get("id").is_none() {
        return None;
    }
    Some(match result(method, &message["params"], room) {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}).to_string(),
        Err(w) => refuse(id, w),
    })
}

fn refuse(id: &Value, w: Wrong) -> String {
    let mut error = json!({"code": w.code, "message": w.message});
    if let Some(data) = w.data {
        error["data"] = data;
    }
    json!({"jsonrpc": "2.0", "id": id, "error": error}).to_string()
}
