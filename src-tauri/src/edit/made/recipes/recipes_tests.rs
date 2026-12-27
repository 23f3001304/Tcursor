use super::*;
use crate::export::looks::made::tests::holds;
use std::collections::HashSet;

fn errors(text: &str) -> Vec<String> {
    let all = read(text).into_iter();
    all.filter_map(|r| match r {
        Ok(r) => holds(&r.made).err().map(|e| format!("{}: {e}", r.key)),
        Err(e) => Some(e),
    })
    .collect()
}

#[test]
fn every_ready_made_effect_can_be_drawn() {
    let bad: Vec<String> = FILES.iter().flat_map(|f| errors(f)).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn ready_made_effects_have_names_of_their_own_and_a_group() {
    let r = ready();
    let keys: HashSet<&str> = r.all.iter().map(|e| e.key.as_str()).collect();
    let names: HashSet<&str> = r.all.iter().map(|e| e.name.as_str()).collect();
    assert_eq!((keys.len(), names.len()), (r.all.len(), r.all.len()));
    for e in &r.all {
        assert!(r.groups.iter().any(|g| g.key == e.group), "{}", e.key);
        assert!(e.secs > 0.0 && !e.say.is_empty(), "{}", e.key);
        assert!(!e.made.knobs.is_empty(), "{} has nothing to turn", e.key);
        for k in &e.made.knobs {
            assert!(
                k.from < k.to && k.from <= k.at && k.at <= k.to,
                "{}: {}",
                e.key,
                k.key
            );
        }
    }
}

// For trying a file out before it is built in: MADE_FILE=path.
#[test]
#[ignore]
fn check_a_file() {
    let path = std::env::var("MADE_FILE").expect("MADE_FILE says which one");
    let bad = errors(&std::fs::read_to_string(path).unwrap());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
