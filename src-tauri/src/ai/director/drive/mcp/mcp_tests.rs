use super::*;
use crate::ai::director::desk::waiting;
use crate::ai::director::fixture::workspace;
use crate::ai::director::tools::TOOLS;
use crate::make::setup::Bench;
use serde_json::{json, Value};
use std::io::Cursor;
use std::path::Path;

struct OneTake {
    folder: String,
    agreed: bool,
}

impl Shelf for OneTake {
    fn agreed(&self) -> bool {
        self.agreed
    }
    fn all(&self) -> Vec<Recording> {
        vec![Recording {
            name: "Boards".into(),
            folder: self.folder.clone(),
            dur_ms: Some(30_000),
        }]
    }
    fn open(&self, _: &str) -> Result<Workspace, AiError> {
        Ok(workspace().0)
    }
}

fn folder(tag: &str) -> ProjectPaths {
    let folder = std::env::temp_dir().join(format!("tcursor-mcp-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    ProjectPaths { folder }
}

// Everything that goes in and comes out, as over the real pipes.
fn talk(p: &ProjectPaths, lines: &[String]) -> Vec<Value> {
    talk_with(p, true, lines)
}

fn talk_with(p: &ProjectPaths, agreed: bool, lines: &[String]) -> Vec<Value> {
    let mut out = Vec::new();
    let shelf = OneTake {
        folder: p.folder.to_string_lossy().into(),
        agreed,
    };
    serve(Cursor::new(lines.join("\n")), &mut out, Box::new(shelf));
    let text = String::from_utf8(out).unwrap();
    text.lines()
        .map(|l| serde_json::from_str(l).expect("one message a line"))
        .collect()
}

fn ask(id: u32, method: &str, params: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

fn new(mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    params
}

fn call(id: u32, name: &str, arguments: Value) -> String {
    ask(
        id,
        "tools/call",
        new(json!({"name": name, "arguments": arguments})),
    )
}

#[test]
fn a_client_of_today_needs_no_handshake() {
    let p = folder("new");
    let out = talk(
        &p,
        &[
            ask(1, "server/discover", new(json!({}))),
            ask(2, "tools/list", new(json!({}))),
            ask(
                3,
                "tools/list",
                json!({"_meta": {"io.modelcontextprotocol/protocolVersion": "2030-01-01"}}),
            ),
            ask(
                4,
                "tools/list",
                json!({"_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28"}}),
            ),
        ],
    );
    assert_eq!(out[0]["result"]["supportedVersions"], json!(["2026-07-28"]));
    assert_eq!(out[1]["result"]["resultType"], "complete");
    let tools = out[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), TOOLS.len() + 2);
    assert_eq!(tools[2]["inputSchema"]["required"][0], "draft");
    assert_eq!(
        (&out[2]["error"]["code"], &out[3]["error"]["code"]),
        (&json!(-32022), &json!(-32602))
    );
    assert_eq!(out[2]["error"]["data"]["requested"], "2030-01-01");
}

#[test]
fn an_older_client_gets_its_handshake() {
    let p = folder("old");
    let hello = json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {}});
    let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string();
    let out = talk(
        &p,
        &[
            ask(1, "initialize", hello),
            note,
            ask(2, "ping", json!({})),
            ask(3, "tools/list", json!({})),
            "{oops".into(),
            ask(4, "sing", json!({})),
        ],
    );
    assert_eq!(out.len(), 5, "a notification gets no answer");
    assert_eq!(out[0]["result"]["protocolVersion"], "2025-06-18");
    assert!(out[0]["result"]["instructions"].as_str().unwrap().len() < 4_096);
    assert_eq!(out[1]["result"], json!({}));
    let tools = out[2]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), TOOLS.len() + 2);
    assert_eq!(
        (&out[3]["error"]["code"], &out[4]["error"]["code"]),
        (&json!(-32700), &json!(-32601))
    );
}

#[test]
fn a_whole_edit_ends_as_a_plan_beside_the_recording() {
    let p = folder("whole");
    let zoom = json!({"do": "zoom", "from": 4, "to": 8, "scale": 2, "follow": true});
    let out = talk(
        &p,
        &[
            call(1, "list_recordings", json!({})),
            call(2, "open_recording", json!({"recording": "Boards"})),
            call(3, "see", json!({"draft": "draft-1", "moments": [5]})),
            call(
                4,
                "apply",
                json!({"draft": "draft-1", "why": "Closer", "ops": [zoom]}),
            ),
            call(
                5,
                "finish",
                json!({"draft": "draft-1", "summary": "Shorter now."}),
            ),
            call(6, "read_edit", json!({"draft": "draft-1"})),
            call(7, "sing", json!({})),
            call(8, "open_recording", json!({"recording": "../secret"})),
        ],
    );
    let text = |i: usize| {
        out[i]["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(text(0), "Boards (30 s)");
    assert!(
        text(1).contains("\"draft-1\"")
            && text(1).contains("# Taste")
            && text(1).contains("Length 30 s")
    );
    assert_eq!(out[2]["result"]["content"][1]["mimeType"], "image/jpeg");
    assert_eq!(out[3]["result"]["isError"], false);
    assert!(text(4).contains("waits for the user"));
    assert_eq!(
        out[5]["result"]["isError"], true,
        "a finished draft is closed"
    );
    assert_eq!(out[6]["error"]["code"], -32602);
    assert!(text(7).contains("There is no recording"));
    let plan = waiting::get(&p).unwrap();
    assert_eq!(
        (plan.steps[0].why.as_str(), plan.note.as_str()),
        ("Closer", "Shorter now.")
    );
    waiting::clear(&p);
    assert!(waiting::get(&p).is_none());
    let _ = std::fs::remove_dir_all(&p.folder);
}

#[test]
fn nothing_of_a_recording_goes_out_before_the_user_agreed() {
    let lines = [
        call(1, "list_recordings", json!({})),
        call(2, "open_recording", json!({"recording": "Boards"})),
        call(3, "see", json!({"draft": "draft-1", "moments": [5]})),
    ];
    for answer in talk_with(&folder("no"), false, &lines) {
        let r = &answer["result"];
        assert_eq!(r["isError"], true);
        assert_eq!(r["content"].as_array().unwrap().len(), 1);
        let text = r["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("Settings, AI") && !text.contains("Boards"));
    }
}

#[test]
fn only_the_last_few_drafts_stay_open() {
    let p = folder("few");
    let mut lines: Vec<String> = (1..=4)
        .map(|i| call(i, "open_recording", json!({"recording": "Boards"})))
        .collect();
    lines.push(call(5, "read_edit", json!({"draft": "draft-1"})));
    lines.push(call(6, "read_edit", json!({"draft": "draft-4"})));
    let out = talk(&p, &lines);
    assert_eq!(
        (&out[4]["result"]["isError"], &out[5]["result"]["isError"]),
        (&json!(true), &json!(false))
    );
}

#[test]
fn the_line_to_add_it_names_this_program() {
    let line = add_line();
    assert!(line.starts_with("claude mcp add --transport stdio --scope user tcursor -- \""));
    assert!(line.ends_with("\" mcp"));
}

struct OneFolder(String);

impl Shelf for OneFolder {
    fn agreed(&self) -> bool {
        true
    }
    fn all(&self) -> Vec<Recording> {
        vec![Recording {
            name: std::env::var("TCURSOR_NAME").unwrap_or("Tide".into()),
            folder: self.0.clone(),
            dur_ms: None,
        }]
    }
    fn open(&self, folder: &str) -> Result<Workspace, AiError> {
        let mut own = Recents.open(folder)?;
        // What is said and made lies in the project, not among the things of the user.
        let bench = Bench {
            own: Path::new(folder).join("own"),
            ..Bench::of_user()
        };
        crate::make::voice::keep::also(bench.voices());
        own.making.bench = Some(bench);
        Ok(own)
    }
}

// For trying the director out with a real client on one folder, without the list of the user's own recordings.
#[test]
#[ignore = "TCURSOR_FOLDER is the project, and a client has to talk to it over the pipes"]
fn serve_one_folder() {
    let Ok(folder) = std::env::var("TCURSOR_FOLDER") else {
        return;
    };
    let (input, output) = crate::platform::own_stdio().unwrap();
    serve(BufReader::new(input), output, Box::new(OneFolder(folder)));
}
