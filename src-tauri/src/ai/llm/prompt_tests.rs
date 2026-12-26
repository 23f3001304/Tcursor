use super::*;
use crate::ai::context::items::{tests::doc, Items};

fn prompt(asked: bool, items: &Items, sees: bool) -> String {
    system_prompt(&Offer { asked, items }, sees)
}

#[test]
fn a_model_without_pictures_is_never_told_about_them() {
    let none = Items::default();
    assert!(!prompt(true, &none, false).contains("still pictures"));
    assert!(prompt(true, &none, false).contains("no pictures"));
    assert!(prompt(true, &none, true).contains("still pictures"));
}

#[test]
fn a_request_leads_and_without_one_the_job_is_to_look_over_everything() {
    let none = Items::default();
    let asked = prompt(true, &none, false);
    assert!(asked.contains("Do exactly that and nothing extra"));
    assert!(!asked.contains("Suggest the few edits"));
    let over = prompt(false, &none, false);
    assert!(over.contains("Suggest the few edits") && !over.contains("REQUEST"));
}

#[test]
fn it_names_every_edit_on_offer_and_no_other() {
    let items = Items::of(&doc(), 60_000, &[]);
    let p = prompt(true, &items, false);
    for k in crate::ai::plan::schema::RENDERABLE_KINDS {
        assert!(p.contains(&format!("\"kind\":\"{}\"", k.name())), "{k:?}");
    }
    assert!(p.contains("already in the edit"));
    let none = Items::default();
    let over = prompt(false, &none, false);
    assert!(!over.contains("\"kind\":\"blur\"") && !over.contains("already in the edit, each"));
}

#[test]
fn the_examples_are_json_the_reader_can_read() {
    let edits: Vec<&str> = EXAMPLES.lines().filter(|l| l.starts_with('{')).collect();
    assert_eq!(edits.len(), 5);
    for e in edits {
        let v: serde_json::Value = serde_json::from_str(e).unwrap();
        assert!(v["edits"].is_array() && v["note"].is_string());
    }
}
