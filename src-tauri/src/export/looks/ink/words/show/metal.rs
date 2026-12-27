use crate::export::looks::core::space::mix;
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{dusk, leave, style};
use crate::export::looks::ink::letters::block::Align;
use crate::export::looks::ink::pen::paint::{hex, Paint, Rgb};
use crate::export::looks::ink::pen::write::{Emoji, Shade};
use crate::export::looks::ink::pen::{Edge, Pen, FILL};

const METALS: [[Rgb; 5]; 4] = [
    [
        hex(0x5b3408),
        hex(0xb9791f),
        hex(0xffe9a8),
        hex(0xc98a2b),
        hex(0x7a4a10),
    ],
    [
        hex(0x39424f),
        hex(0x8d99a8),
        hex(0xffffff),
        hex(0x9aa6b5),
        hex(0x4b5563),
    ],
    [
        hex(0x1f5f9c),
        hex(0x2f9ad0),
        hex(0xffe3b0),
        hex(0xff7a4a),
        hex(0xb32a2a),
    ],
    [
        hex(0x3aa6c9),
        hex(0x8be0c0),
        hex(0xfff6d6),
        hex(0xffb08a),
        hex(0xef7f9a),
    ],
];
const WHITE: Rgb = hex(0xffffff);

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let m = METALS[n.o.pick("metal").min(3)];
    let room = pen.page.room(0.7, 4);
    let b = pen.set(
        said(n, "text"),
        style(&n.o),
        190.0 + 150.0 * n.s,
        room,
        Align::Middle,
    );
    if b.empty() {
        return;
    }
    let place = n.o.pick("place");
    let e = n.c.smooth(0.3, 1.2) * leave(n, 4.5, 5.0);
    dusk(pen, place, b.high, e);
    let (z, w) = (b.size, b.wide);
    pen.alpha = e;
    pen.shift(pen.page.size[0] / 2.0, pen.page.stand(place, b.high));
    pen.scale(mix(1.12, 1.0, e), mix(1.12, 1.0, e));
    pen.cast(&b, 0..b.spots.len(), 0.0, 0.0, Shade::of(WHITE, 1.25));
    pen.emoji = Emoji::Shape;
    pen.write(&b, 0.0, z * 0.022, m[0]);
    let q = (n.c.run * 0.42) % 1.5 - 0.25;
    let shine = |q: f32| [-w / 2.0 + w * q, 0.0];
    for line in &b.lines {
        let on = line.spots.clone();
        let at = |by: f32| [0.0, line.y + z * by];
        let rim = [(WHITE, 0.9), (WHITE, 0.1), (m[2], 1.0), (m[2], 1.0)];
        let rim = Paint::four(rim, [0.5, 1.0], at(-0.44), at(0.36));
        let edge = Edge {
            outer: z * 0.013,
            inner: -z * 0.006,
            soft: 0.0,
        };
        pen.some(&b, on.clone(), 0.0, 0.0, edge, rim);
        // Sky above, a hard horizon, ground below: that is what makes it look like metal.
        let low = Paint::two((m[0], 1.0), (m[3], 1.0), at(0.05), at(0.42));
        pen.emoji = Emoji::Own;
        pen.some(&b, on.clone(), 0.0, 0.0, FILL, low);
        pen.emoji = Emoji::Skip;
        let sky = [(m[1], 1.0), (m[2], 1.0), (m[1], 1.0), (m[0], 0.0)];
        let sky = Paint::four(sky, [0.536, 0.894], at(-0.42), at(0.05));
        pen.some(&b, on.clone(), 0.0, 0.0, FILL, sky);
        let mut run = Paint::four(
            [(WHITE, 0.0), (WHITE, 0.95), (WHITE, 0.0), (WHITE, 0.0)],
            [0.5, 1.0],
            shine(q - 0.13),
            shine(q + 0.13),
        );
        run.from[1] = line.y - z * 0.4;
        run.to[1] = line.y + z * 0.4;
        // The gleam runs over the emoji as well.
        pen.emoji = Emoji::Shape;
        pen.some(&b, on, 0.0, 0.0, FILL, run);
    }
}
