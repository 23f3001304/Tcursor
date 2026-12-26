use anyhow::{anyhow, Context, Result};
use std::io::Read;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::thread::JoinHandle;

const LAST_WORDS: usize = 600;

// A program that works beside this one. Dropping it before `finish` stops it.
pub struct Worker {
    name: &'static str,
    child: Child,
    said: Option<JoinHandle<String>>,
}

impl Worker {
    pub fn start(name: &'static str, cmd: &mut Command) -> Result<Self> {
        let mut child = cmd
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("start {name}"))?;
        let said = child.stderr.take().map(|mut e| {
            std::thread::spawn(move || {
                let mut text = Vec::new();
                let _ = e.read_to_end(&mut text);
                let text = String::from_utf8_lossy(&text).trim().to_string();
                let last = text.char_indices().rev().nth(LAST_WORDS);
                text[last.map_or(0, |(i, _)| i)..].to_string()
            })
        });
        Ok(Self { name, child, said })
    }

    pub fn stdin(&mut self) -> Option<&mut ChildStdin> {
        self.child.stdin.as_mut()
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    pub fn finish(&mut self) -> Result<()> {
        drop(self.child.stdin.take());
        let status = self.child.wait();
        let status = status.with_context(|| format!("wait for {}", self.name))?;
        let said = self.said.take().and_then(|h| h.join().ok());
        match status.success() {
            true => Ok(()),
            false => Err(anyhow!(
                "{} stopped ({status}): {}",
                self.name,
                said.unwrap_or_default()
            )),
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop();
    }
}
