use super::*;
use crate::export::looks::core::space::Mat;
use crate::export::looks::ink::kit::plain;
use crate::export::looks::ink::letters::block::{Align, Room};
use paint::{hex, INK};

const STAYS: Mat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const ROOM: Room = Room {
    wide: 1e6,
    high: 1e6,
    rows: 1,
};

fn pen(out: [f32; 2]) -> Pen {
    Pen::new(Page::of(out, STAYS))
}

#[test]
fn the_short_side_of_the_page_is_always_1080() {
    assert_eq!(Page::of([3840.0, 2160.0], STAYS).size, [1920.0, 1080.0]);
    assert_eq!(Page::of([720.0, 1280.0], STAYS).size, [1080.0, 1920.0]);
}

#[test]
fn moves_are_undone_when_a_part_is_done() {
    let mut p = pen([1920.0, 1080.0]);
    p.shift(10.0, 20.0);
    p.apart(|p| {
        p.alpha = 0.2;
        p.scale(2.0, 2.0);
        p.turn(1.0);
        p.within([0.0, 0.0, 5.0, 5.0], 0.0);
    });
    assert_eq!(
        (p.at, p.alpha, p.clip),
        (flat([1.0, 0.0, 0.0, 1.0, 10.0, 20.0]), 1.0, None)
    );
}

#[test]
fn the_last_move_comes_first() {
    let mut p = pen([1920.0, 1080.0]);
    p.shift(100.0, 0.0);
    p.scale(2.0, 3.0);
    assert_eq!(p.onto([10.0, 10.0]), [120.0, 30.0]);
    p.turn(std::f32::consts::FRAC_PI_2);
    let [x, y] = p.onto([10.0, 0.0]);
    assert!((x - 100.0).abs() < 1e-4 && (y - 30.0).abs() < 1e-4);
}

#[test]
fn a_clip_leads_the_page_into_its_box() {
    let mut p = pen([1920.0, 1080.0]);
    p.shift(100.0, 50.0);
    p.turn(0.7);
    p.within([10.0, 0.0, 30.0, 40.0], 3.0);
    let c = p.clip.unwrap();
    let [x, y] = p.onto([20.0, 20.0]);
    let mid = [
        c.to[0] * x + c.to[2] * y + c.to[4],
        c.to[1] * x + c.to[3] * y + c.to[5],
    ];
    assert!(mid[0].abs() < 1e-3 && mid[1].abs() < 1e-3, "{mid:?}");
    assert_eq!((c.half, c.round), ([10.0, 20.0], 3.0));
}

#[test]
fn what_cannot_be_seen_is_not_drawn() {
    let mut p = pen([1920.0, 1080.0]);
    p.apart(|p| {
        p.alpha = 0.0;
        p.fill([0.0, 0.0, 9.0, 9.0], 0.0, INK);
    });
    p.apart(|p| {
        p.scale(0.0, 1.0);
        p.fill([0.0, 0.0, 9.0, 9.0], 0.0, INK);
    });
    p.fill([9.0, 0.0, 0.0, 9.0], 0.0, INK);
    p.apart(|p| {
        p.within([5.0, 5.0, 5.0, 9.0], 0.0);
        p.fill([0.0, 0.0, 9.0, 9.0], 0.0, INK);
    });
    let ink = p.done();
    assert_eq!((ink.quads.len(), ink.atlas.id), (0, 0));
}

#[test]
fn letters_get_their_place_in_the_atlas() {
    let mut p = pen([1920.0, 1080.0]);
    let b = p.set("Aa A", plain(780, 0.0, 1.0), 100.0, ROOM, Align::Left);
    p.write(&b, 0.0, 0.0, hex(0xffffff));
    let ink = p.done();
    assert_eq!(ink.quads.len(), 3);
    let on: Vec<[f32; 4]> = ink.quads.iter().map(|q| q.0[3]).collect();
    assert!(on[0] == on[2] && on[0] != on[1]);
    let (w, h) = (ink.atlas.size.0 as f32, ink.atlas.size.1 as f32);
    assert!(on
        .iter()
        .all(|a| a[0] >= 0.0 && a[2] <= w && a[3] <= h && a[2] > a[0]));
    assert_eq!(ink.atlas.data.len(), (w * h) as usize);
}

#[test]
fn letters_that_come_later_are_in_the_atlas_already() {
    let id = |drawn: usize| {
        let mut p = pen([1920.0, 1080.0]);
        let b = p.set("Hello", plain(780, 0.0, 1.0), 100.0, ROOM, Align::Left);
        p.some(&b, 0..drawn, 0.0, 0.0, FILL, INK);
        p.done().atlas.id
    };
    assert_eq!(id(1), id(5));
}

#[test]
fn a_shadow_does_not_show_through_a_card_that_fades() {
    for i in 1..10 {
        let mut pen = pen([1920.0, 1080.0]);
        pen.alpha = i as f32 / 10.0;
        pen.card([0.0, 0.0, 400.0, 300.0], 20.0, [1.0; 3], 1.0);
        let much = |q: &Quad| (q.0[6][0] / 4096.0).floor() / 4095.0;
        let ink = pen.done();
        // A shadow too thin to be seen is not drawn at all.
        let (card, dark) = ink.quads.split_last().unwrap();
        let (card, dark) = (much(card), dark.iter().map(much).sum::<f32>());
        assert!(dark * (1.0 - card) < 0.04, "{dark} under {card}");
    }
}
