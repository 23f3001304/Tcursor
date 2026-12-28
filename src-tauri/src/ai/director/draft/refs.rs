use crate::edit::ops::api::EditOp;
use serde_json::Value;

// Every place of an op that names an object of the recording: what a look is for, a picture in a drawing, a
// spotlight.
fn each(v: &mut Value, see: &mut dyn FnMut(&mut String)) {
    match v {
        Value::Object(o) => o.iter_mut().for_each(|(key, v)| match v {
            Value::String(s) if key == "only" || key == "object" => see(s),
            v => each(v, see),
        }),
        Value::Array(all) => all.iter_mut().for_each(|v| each(v, see)),
        _ => {}
    }
}

// The same op with other names for its objects. None as soon as one of them has none.
pub fn renamed(op: &EditOp, to: impl Fn(&str) -> Option<String>) -> Option<EditOp> {
    let mut v = serde_json::to_value(op).ok()?;
    let (mut all, mut some) = (true, false);
    each(&mut v, &mut |s| match to(s) {
        Some(new) => (*s, some) = (new, true),
        None => all = false,
    });
    match (all, some) {
        (false, _) => None,
        (true, false) => Some(op.clone()),
        (true, true) => serde_json::from_value(v).ok(),
    }
}
