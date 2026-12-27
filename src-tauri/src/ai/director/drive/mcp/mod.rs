use crate::ai::director::desk::choice::{self, Choice};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::error::AiError;
use crate::session::paths::ProjectPaths;
use crate::session::project::recents;
use room::{Recording, Room, Shelf};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

mod room;
mod rpc;

// The recordings the user has opened in TCursor lately, and only those: a name from outside never
// becomes a path.
struct Recents;

impl Shelf for Recents {
    fn agreed(&self) -> bool {
        Choice::load_from(&choice::path()).agreed
    }

    fn all(&self) -> Vec<Recording> {
        recents::shown()
            .into_iter()
            .map(|r| Recording {
                name: r.project.name,
                folder: r.project.folder,
                dur_ms: r.duration_ms,
            })
            .collect()
    }

    fn open(&self, folder: &str) -> Result<Workspace, AiError> {
        Workspace::open(&ProjectPaths {
            folder: folder.into(),
        })
    }
}

pub fn serve(input: impl BufRead, mut output: impl Write, shelf: Box<dyn Shelf>) {
    let mut room = Room::new(shelf);
    for line in input.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let Some(answer) = rpc::answer(&line, &mut room) else {
            continue;
        };
        if writeln!(output, "{answer}")
            .and_then(|_| output.flush())
            .is_err()
        {
            break;
        }
    }
}

// `tcursor-scaffold.exe mcp`: talks over the pipes it was started with until they close.
pub fn serve_stdio() {
    let Ok((input, output)) = crate::platform::own_stdio() else {
        return;
    };
    let exe = std::env::current_exe().unwrap_or_default();
    crate::process::proc::init_ffmpeg(exe.parent().map(Path::to_path_buf));
    serve(BufReader::new(input), output, Box::new(Recents));
}

// What the user pastes into a terminal to give their own Claude this server.
pub fn add_line() -> String {
    let exe = std::env::current_exe().unwrap_or_default();
    format!(
        "claude mcp add --transport stdio --scope user tcursor -- \"{}\" mcp",
        exe.display()
    )
}

#[cfg(test)]
#[path = "mcp_tests.rs"]
mod tests;
