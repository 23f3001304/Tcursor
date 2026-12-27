use crate::ai::director::draft::plan::Plan;
use crate::process::proc::tmp_sibling;
use crate::session::paths::ProjectPaths;
use std::path::PathBuf;

// A plan that an AI outside the app made, waiting beside the project for the user to look at.
fn file(p: &ProjectPaths) -> PathBuf {
    p.folder.join("ai-plan.json")
}

pub fn put(p: &ProjectPaths, plan: &Plan) -> std::io::Result<()> {
    let (file, tmp) = (file(p), tmp_sibling(&file(p)));
    std::fs::write(&tmp, serde_json::to_vec_pretty(plan)?)?;
    std::fs::rename(&tmp, &file)
}

pub fn get(p: &ProjectPaths) -> Option<Plan> {
    let bytes = std::fs::read(file(p)).ok()?;
    let plan: Plan = serde_json::from_slice(&bytes).ok()?;
    (!plan.steps.is_empty() || !plan.note.is_empty()).then_some(plan)
}

pub fn clear(p: &ProjectPaths) {
    let _ = std::fs::remove_file(file(p));
}
