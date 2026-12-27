use super::*;
use std::collections::HashSet;

#[test]
fn every_name_in_the_catalogue_is_there_once() {
    let c = catalog();
    let keys: HashSet<&str> = c.looks.iter().map(|e| e.key.as_str()).collect();
    let names: HashSet<&str> = c.looks.iter().map(|e| e.name.as_str()).collect();
    assert_eq!((keys.len(), names.len()), (c.looks.len(), c.looks.len()));
    assert_eq!((c.looks.len(), c.mixes.len()), (140, 18));
    for e in &c.looks {
        assert!(c.groups.iter().any(|g| g.key == e.group), "{}", e.key);
        assert!(e.secs > 0.0 && e.best_secs() < e.secs, "{}", e.key);
        assert!(!e.say.is_empty(), "{}", e.key);
    }
}

#[test]
fn every_setting_starts_with_a_value_it_can_take() {
    for e in &catalog().looks {
        let keys: HashSet<&str> = e.set.iter().map(|s| s.key.as_str()).collect();
        assert_eq!(keys.len(), e.set.len(), "{}", e.key);
        for s in &e.set {
            assert!(s.takes(&s.first), "{}: {}", e.key, s.key);
            assert_eq!(
                s.choices.is_empty(),
                s.kind != Kind::Pick,
                "{}: {}",
                e.key,
                s.key
            );
            assert!(
                s.to.is_empty() || s.to.len() == s.choices.len(),
                "{}: {}",
                e.key,
                s.key
            );
            let Some(when) = &s.when else { continue };
            let other = e.set.iter().find(|o| o.key == when.key);
            let there = other.is_some_and(|o| o.choices.iter().any(|c| c.key == when.is));
            assert!(
                there,
                "{}: {} waits for something that is not there",
                e.key, s.key
            );
        }
    }
}

#[test]
fn a_mix_is_made_of_looks_that_can_be_on_together() {
    for m in &catalog().mixes {
        let places: HashSet<Place> = m
            .parts
            .iter()
            .map(|p| entry(&p.look).unwrap().place)
            .collect();
        assert_eq!(places.len(), m.parts.len(), "{}", m.key);
        for p in &m.parts {
            let e = entry(&p.look).unwrap();
            for (k, v) in &p.set {
                let s = e.set.iter().find(|s| s.key == *k);
                assert!(s.is_some_and(|s| s.takes(v)), "{}: {} {k}", m.key, p.look);
            }
        }
    }
}
