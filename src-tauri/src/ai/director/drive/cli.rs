use super::{Driver, Job};
use crate::ai::director::desk::waiting;
use crate::ai::director::prompt;
use crate::ai::director::tools::tool;
use crate::ai::error::AiError;
use crate::process::proc::ffcmd;
use crate::session::paths::ProjectPaths;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const PREFIX: &str = "mcp__tcursor__";
const MOST_TURNS: &str = "60";

// Claude Code on this computer, driven through our own MCP server. For trying the director out
// without a key; never the way for users.
pub struct ClaudeCode {
    paths: ProjectPaths,
    model: String,
}

fn config() -> Value {
    let exe = std::env::current_exe().unwrap_or_default();
    json!({"mcpServers": {"tcursor": {"command": exe, "args": ["mcp"]}}})
}

// The plain words for one line of its output, when that line calls one of our tools.
pub fn doing(line: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(line).unwrap_or_default();
    let calls = v["message"]["content"].as_array().into_iter().flatten();
    calls
        .filter(|b| b["type"] == "tool_use")
        .filter_map(|b| {
            let name = b["name"].as_str()?.strip_prefix(PREFIX)?;
            Some(tool(name)?.doing(&b["input"]))
        })
        .collect()
}

impl ClaudeCode {
    pub fn new(paths: &ProjectPaths, model: &str) -> Self {
        Self {
            paths: ProjectPaths {
                folder: paths.folder.clone(),
            },
            model: model.into(),
        }
    }

    fn command(&self, program: &str, config: &PathBuf) -> Command {
        let mut c = ffcmd(program);
        c.args(["-p", "--output-format", "stream-json", "--verbose"])
            .arg("--mcp-config")
            .arg(config)
            .args(["--strict-mcp-config", "--tools", ""])
            .args(["--allowedTools", "mcp__tcursor__*"])
            .args(["--no-session-persistence", "--max-turns", MOST_TURNS])
            .args(["--model", &self.model])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        c
    }

    fn start(&self, config: &PathBuf) -> Result<Child, AiError> {
        ["claude", "claude.cmd"]
            .iter()
            .find_map(|program| self.command(program, config).spawn().ok())
            .ok_or_else(AiError::no_claude_code)
    }

    fn talk(&self, child: &mut Child, job: &mut Job) -> Result<(), AiError> {
        let folder = self.paths.folder.to_string_lossy();
        let ask = format!(
            "Open the recording \"{folder}\" with open_recording and work by the guide it gives you.\n\n{}",
            prompt::opening(job.ask)
        );
        let (input, output) = (child.stdin.take(), child.stdout.take());
        let (Some(mut input), Some(output)) = (input, output) else {
            return Err(AiError::no_claude_code());
        };
        input
            .write_all(ask.as_bytes())
            .map_err(|_| AiError::no_claude_code())?;
        drop(input);
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let lines = BufReader::new(output).lines().map_while(Result::ok);
            lines.take_while(|l| tx.send(l.clone()).is_ok()).count();
        });
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(line) => doing(&line).iter().for_each(|l| (job.tell)(l)),
                Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
                Err(mpsc::RecvTimeoutError::Timeout) if job.stopped() => {
                    return Err(AiError::stopped())
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }
}

impl Driver for ClaudeCode {
    fn direct(&self, job: &mut Job) -> Result<(), AiError> {
        waiting::clear(&self.paths);
        let file = std::env::temp_dir().join(format!("tcursor-mcp-{}.json", std::process::id()));
        std::fs::write(&file, config().to_string()).map_err(|_| AiError::no_claude_code())?;
        let ended = self.start(&file).and_then(|mut child| {
            let ended = self.talk(&mut child, job);
            let _ = child.kill();
            let _ = child.wait();
            ended
        });
        let _ = std::fs::remove_file(&file);
        ended?;
        let plan = waiting::get(&self.paths).ok_or_else(AiError::unreadable)?;
        waiting::clear(&self.paths);
        job.ws.take_over(plan);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_output_is_told_in_the_same_plain_words() {
        let line = json!({"type": "assistant", "message": {"content": [
            {"type": "text", "text": "Hm."},
            {"type": "tool_use", "name": "mcp__tcursor__see", "input": {"moments": [1]}},
            {"type": "tool_use", "name": "mcp__tcursor__apply", "input": {"why": "Adding a title"}},
            {"type": "tool_use", "name": "Bash", "input": {}},
        ]}});
        assert_eq!(
            doing(&line.to_string()),
            ["Watching the recording", "Adding a title"]
        );
        assert!(doing("not json").is_empty());
    }
}
