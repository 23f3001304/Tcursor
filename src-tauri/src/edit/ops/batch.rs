use crate::edit::ops::api::EditOp;

pub fn flatten(op: EditOp) -> Vec<EditOp> {
    let mut stack = vec![op];
    let mut out = Vec::new();
    while let Some(op) = stack.pop() {
        match op {
            EditOp::Batch { ops } => stack.extend(ops.into_iter().rev()),
            op => out.push(op),
        }
    }
    out
}

#[cfg(test)]
#[path = "batch_tests.rs"]
mod tests;
