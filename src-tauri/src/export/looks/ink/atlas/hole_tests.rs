use super::*;
use crate::edit::words::ink::Face;
use crate::export::looks::ink::free::set::style;

fn of(c: char) -> Option<Hole> {
    let face = Face {
        weight: 800,
        ..Face::default()
    };
    hole(&style(&face).face().glyph(c).unwrap())
}

#[test]
fn the_opening_of_a_letter_or_its_dot_is_found() {
    let o = of('O').unwrap();
    let mid = (o.at[0] + o.at[2]) / 2.0;
    let ink = style(&Face::default()).face().glyph('O').unwrap().ink;
    assert!(!o.ink && o.room > 0.1, "{o:?}");
    assert!((mid - (ink[0] + ink[2]) / 2.0).abs() < 0.05);
    let i = of('i').unwrap();
    assert!(i.ink && i.at[3] < -0.4, "above the stem: {i:?}");
    assert!(of('B').is_some_and(|b| !b.ink));
    assert_eq!([of('L'), of('T'), of(' ')], [None; 3]);
}
