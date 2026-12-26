use super::flatten;
use crate::edit::model::EditDoc;
use crate::edit::ops::api::{apply, EditOp};

fn zoom(at_ms: u32) -> EditOp {
    EditOp::AddZoom { at_ms, dur_ms: 500 }
}

fn starts(doc: &EditDoc) -> Vec<u32> {
    doc.zooms.iter().map(|z| z.start_ms).collect()
}

#[test]
fn a_batch_applies_its_ops_in_order_as_one_operation() {
    let mut doc = EditDoc {
        clip_ms: 10_000,
        ..Default::default()
    };
    let op: EditOp = serde_json::from_str(
        r#"{"op":"batch","ops":[
            {"op":"add_zoom","at_ms":1000,"dur_ms":500},
            {"op":"add_cut","start_ms":4000,"end_ms":5000},
            {"op":"add_zoom","at_ms":2000,"dur_ms":500},
            {"op":"remove_zoom","id":"z0"}]}"#,
    )
    .unwrap();
    apply(&mut doc, op);
    assert_eq!(starts(&doc), vec![2000]);
    assert_eq!(doc.cuts.len(), 1);
}

#[test]
fn an_empty_batch_changes_nothing() {
    let mut doc = EditDoc::default();
    apply(&mut doc, EditOp::Batch { ops: vec![] });
    assert_eq!(doc, EditDoc::default());
}

#[test]
fn a_nested_batch_keeps_the_order_it_reads_in() {
    let op = EditOp::Batch {
        ops: vec![
            zoom(1),
            EditOp::Batch {
                ops: vec![zoom(2), EditOp::Batch { ops: vec![zoom(3)] }],
            },
            zoom(4),
        ],
    };
    assert_eq!(flatten(op), vec![zoom(1), zoom(2), zoom(3), zoom(4)]);
}

#[test]
fn a_very_deep_batch_does_not_run_out_of_stack() {
    let mut op = zoom(700);
    for _ in 0..200_000 {
        op = EditOp::Batch { ops: vec![op] };
    }
    let mut doc = EditDoc::default();
    apply(&mut doc, op);
    assert_eq!(starts(&doc), vec![700]);
}
