use crate::ai::director::desk::waiting;
use crate::ai::director::draft::time::say;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::prompt;
use crate::ai::director::tools::{run, run_alone, tool, Reply, Tool, ALONE, TOOLS};
use crate::ai::error::AiError;
use crate::session::paths::ProjectPaths;
use serde_json::{json, Value};

// Every open draft holds a renderer and its films, so only the last few stay.
const MOST_DRAFTS: usize = 3;

pub struct Recording {
    pub name: String,
    pub folder: String,
    pub dur_ms: Option<u32>,
}

// Where recordings come from. A trait so that the server can be tested without any.
pub trait Shelf {
    fn agreed(&self) -> bool;
    fn all(&self) -> Vec<Recording>;
    fn open(&self, folder: &str) -> Result<Workspace, AiError>;
}

struct Draft {
    handle: String,
    folder: String,
    ws: Workspace,
}

pub struct Room {
    shelf: Box<dyn Shelf>,
    drafts: Vec<Draft>,
    opened: u32,
}

const NOT_AGREED: &str = "The user has not allowed this yet, so nothing of their recordings can be shown. Ask them to open TCursor, Settings, AI, and switch on \"Let Claude see my recordings\". Then try again";

const LIST: &str = "list_recordings";
const OPEN: &str = "open_recording";

fn listed(t: &Tool) -> Value {
    let mut schema = t.schema();
    if ALONE.contains(&t.name) {
        return json!({"name": t.name, "title": t.title, "description": t.say(), "inputSchema": schema});
    }
    schema["properties"]["draft"] =
        json!({"type": "string", "description": "The draft that open_recording gave you."});
    if let Some(needed) = schema["required"].as_array_mut() {
        needed.insert(0, "draft".into());
    }
    json!({"name": t.name, "title": t.title, "description": t.say(), "inputSchema": schema})
}

pub fn tools() -> Vec<Value> {
    let mut all = vec![
        json!({
            "name": LIST,
            "title": "Listing the recordings",
            "description": "The recordings the user opened in TCursor lately, the last one first.",
            "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false},
        }),
        json!({
            "name": OPEN,
            "title": "Opening the recording",
            "description": "Open a recording to edit it. Gives you a draft, which every other tool needs, the guide to directing with these tools, and the facts about the recording. Read the guide before you edit. The user's project does not change: finish hands them your steps as a plan, and they decide in TCursor.",
            "inputSchema": {
                "type": "object",
                "properties": {"recording": {
                    "type": "string", "description": "The name, as list_recordings gives it.",
                }},
                "required": ["recording"],
                "additionalProperties": false,
            },
        }),
    ];
    all.extend(TOOLS.iter().map(listed));
    all
}

impl Room {
    pub fn new(shelf: Box<dyn Shelf>) -> Self {
        Self {
            shelf,
            drafts: Vec::new(),
            opened: 0,
        }
    }

    fn list(&self) -> Reply {
        let lines: Vec<String> = self
            .shelf
            .all()
            .iter()
            .map(|r| match r.dur_ms {
                Some(ms) => format!("{} ({} s)", r.name, say(ms)),
                None => r.name.clone(),
            })
            .collect();
        if lines.is_empty() {
            return Reply::text(
                "There are no recordings yet. The user has to record or open one in TCursor first.",
            );
        }
        Reply::text(lines.join("\n"))
    }

    fn open(&mut self, name: &str) -> Reply {
        let all = self.shelf.all();
        let Some(r) = all.iter().find(|r| r.name == name || r.folder == name) else {
            let names: Vec<&str> = all.iter().map(|r| r.name.as_str()).collect();
            return Reply::error(format!(
                "There is no recording \"{name}\". There is {}",
                names.join(", ")
            ));
        };
        let mut ws = match self.shelf.open(&r.folder) {
            Ok(ws) => ws,
            Err(e) => return Reply::error(e.message),
        };
        let facts = tool("look_at_recording").map(|t| run(t, &mut ws, &Value::Null).text);
        self.opened += 1;
        let handle = format!("draft-{}", self.opened);
        self.drafts.push(Draft {
            handle: handle.clone(),
            folder: r.folder.clone(),
            ws,
        });
        if self.drafts.len() > MOST_DRAFTS {
            self.drafts.remove(0);
        }
        Reply::text(format!(
            "The draft is \"{handle}\". Give it to every tool.\n\n{}\n\n# The recording \"{}\"\n\n{}",
            prompt::guide(),
            r.name,
            facts.unwrap_or_default()
        ))
    }

    // `None` when there is no such tool.
    pub fn call(&mut self, name: &str, given: &Value) -> Option<Reply> {
        let known = [LIST, OPEN].contains(&name) || tool(name).is_some();
        // INVARIANT: neither names nor pictures of recordings go out before the user agreed.
        if known && !self.shelf.agreed() {
            return Some(Reply::error(NOT_AGREED));
        }
        match name {
            LIST => return Some(self.list()),
            OPEN => return Some(self.open(given["recording"].as_str().unwrap_or_default())),
            _ => {}
        }
        let t = tool(name)?;
        if ALONE.contains(&name) {
            return Some(run_alone(t, given));
        }
        let handle = given["draft"].as_str().unwrap_or_default();
        let Some(i) = self.drafts.iter().position(|d| d.handle == handle) else {
            return Some(Reply::error(
                "This draft is not open any more, or never was. Call open_recording and use the draft it gives you",
            ));
        };
        let mut given = given.clone();
        if let Some(o) = given.as_object_mut() {
            o.remove("draft");
        }
        let reply = run(t, &mut self.drafts[i].ws, &given);
        if self.drafts[i].ws.done.is_none() {
            return Some(reply);
        }
        // INVARIANT: a finished draft is closed. The user may keep its steps at any moment, and
        // going on with it would hand them the same steps a second time.
        let d = self.drafts.remove(i);
        let to = ProjectPaths {
            folder: d.folder.into(),
        };
        Some(match waiting::put(&to, &d.ws.plan()) {
            Ok(()) => Reply::text(
                "The plan waits for the user in TCursor, in the editor of this recording. This draft is closed. To change more, open the recording again after they decided.",
            ),
            Err(_) => Reply::error("The plan could not be put beside the recording"),
        })
    }
}
