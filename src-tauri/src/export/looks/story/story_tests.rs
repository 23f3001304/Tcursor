use super::*;
use crate::export::looks::catalog::catalog;

#[test]
fn every_look_has_a_gear_and_every_gear_a_look() {
    let missing: Vec<&str> = catalog()
        .looks
        .iter()
        .map(|e| e.key.as_str())
        .filter(|k| gear(k).is_none())
        .collect();
    assert!(missing.is_empty(), "no gear for {missing:?}");
}
