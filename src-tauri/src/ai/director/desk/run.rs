use super::choice::{Choice, Way};
use crate::ai::director::draft::keep::replay;
use crate::ai::director::draft::plan::Plan;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::drive::claude::Claude;
use crate::ai::director::drive::cli::ClaudeCode;
use crate::ai::director::drive::{Driver, Job};
use crate::ai::error::AiError;
use crate::ai::plan::schema::AiAsk;
use crate::edit::model::EditDoc;
use crate::make::voice;
use crate::ports::secrets::SecretPort;
use crate::session::paths::ProjectPaths;
use serde::Serialize;
use std::sync::atomic::AtomicBool;

pub const KEY_NAME: &str = "anthropic-key";

pub fn driver(
    c: &Choice,
    secrets: &dyn SecretPort,
    paths: &ProjectPaths,
) -> Result<Box<dyn Driver>, AiError> {
    // INVARIANT: no picture leaves this computer before the user agreed to it.
    if !c.agreed {
        return Err(AiError::not_agreed());
    }
    if c.way == Way::Cli {
        return Ok(Box::new(ClaudeCode::new(paths, &c.model)));
    }
    let key = secrets.get(KEY_NAME).ok_or_else(AiError::no_key)?;
    Ok(Box::new(Claude::new(key, &c.model)))
}

// One request from beginning to end. What was ready when it broke off is still offered.
pub fn direct(
    driver: &dyn Driver,
    ws: &mut Workspace,
    ask: &AiAsk,
    tell: &dyn Fn(&str),
    stop: &AtomicBool,
) -> Result<Plan, AiError> {
    let mut job = Job {
        ask,
        ws: &mut *ws,
        tell,
        stop,
    };
    let ended = driver.direct(&mut job);
    let mut plan = ws.plan();
    match ended {
        Err(e) if plan.steps.is_empty() => return Err(e),
        Err(e) => plan.note = format!("{} These steps were ready.", e.message),
        Ok(()) => {}
    }
    Ok(plan)
}

#[derive(Serialize, Debug)]
pub struct Kept {
    pub doc: EditDoc,
    // The reasons of steps that no longer fit the edit.
    pub lost: Vec<String>,
}

pub fn keep(paths: &ProjectPaths, plan: &Plan, off: &[String]) -> Result<Kept, String> {
    let (doc, lost) = crate::edit::commands::change_saved(paths, |doc| replay(doc, plan, off))?;
    super::waiting::clear(paths);
    let said = doc.sounds.iter().filter_map(|s| s.speech.as_deref());
    voice::keep::bring(&paths.folder, said.map(|s| s.file.as_str()));
    Ok(Kept { doc, lost })
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
