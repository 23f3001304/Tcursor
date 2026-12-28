use crate::ai::director::draft::workspace::Workspace;
use serde_json::Value;

// One graphic more or less is no film.
const FILM: usize = 3;

// A film out of graphics that nobody has sketched.
pub fn missing(w: &Workspace) -> Vec<String> {
    let drawn = w.draft.looks.iter().filter(|k| k.art.is_some()).count();
    let bare = w.board.frames.is_empty() && drawn >= FILM;
    let say = "There is no storyboard of this film. Call storyboard with the main frames as they are now, and look at what is weak: what goes over from one to the next, where they are alike, where there is no depth. Then correct the film.";
    bare.then(|| say.to_string()).into_iter().collect()
}

// The same, on a line of its own, after ops that drew something.
pub fn after(w: &Workspace, ops: &[Value]) -> String {
    let drew = ops.iter().any(|op| !op["art"].is_null());
    let all = missing(w).into_iter().filter(|_| drew);
    all.map(|say| format!("\n{say}")).collect()
}
