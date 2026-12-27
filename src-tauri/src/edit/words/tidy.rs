use super::finish::Finish;
use super::ink::{Accent, Back, Face, Ink, WHITE};
use super::motion::{Pose, Step, Wave, What};
use super::own::Stuff;
use super::place::{Behind, Spot};
use super::{
    Words, MAX_CHARS, MAX_ECHOES, MAX_FINISHES, MAX_MARKS, MAX_PLAYS, MAX_STEPS, MAX_WAVES,
};
use crate::export::looks::core::opts::rgb;
use crate::export::looks::ink::letters::fonts::cut::{SLANT, WIDTH};

const FAR: f32 = 40.0;
const TONES: usize = 4;

fn within(v: &mut f32, lo: f32, hi: f32) {
    *v = if v.is_finite() { v.clamp(lo, hi) } else { lo };
}

fn share(v: &mut f32) {
    within(v, 0.0, 1.0);
}

fn tone(t: &mut Option<String>) {
    *t = t.take().filter(|t| rgb(t).is_some());
}

fn tones(all: &mut Vec<String>) {
    all.retain(|t| rgb(t).is_some());
    all.truncate(TONES);
}

fn face(f: &mut Face) {
    f.weight = f.weight.clamp(1, 1000);
    within(&mut f.width, WIDTH[0], WIDTH[1]);
    within(&mut f.slant, 0.0, SLANT);
    share(&mut f.round);
    within(&mut f.size, 0.01, 1.0);
    within(&mut f.space, -0.15, 2.0);
    within(&mut f.leap, 0.5, 3.0);
}

fn finishes(all: &mut Vec<Finish>) {
    all.truncate(MAX_FINISHES);
    all.iter_mut().for_each(|f| share(&mut f.much));
}

fn ink(i: &mut Ink) {
    share(&mut i.alpha);
    within(&mut i.light, 0.0, 2.0);
    tones(&mut i.tones);
    if i.tones.is_empty() {
        i.tones.push(WHITE.into());
    }
    within(&mut i.angle, -360.0, 360.0);
    within(&mut i.flow, -4.0, 4.0);
    for v in [
        &mut i.rim,
        &mut i.shadow,
        &mut i.glow,
        &mut i.deep,
        &mut i.shine,
    ] {
        share(v);
    }
    for t in [&mut i.rim_tone, &mut i.glow_tone, &mut i.deep_tone] {
        tone(t);
    }
    finishes(&mut i.finish);
    stuff(&mut i.stuff);
}

fn stuff(s: &mut Stuff) {
    within(&mut s.scale, 0.05, 20.0);
    within(&mut s.speed, -10.0, 10.0);
    for v in [&mut s.bevel, &mut s.gloss, &mut s.metal] {
        share(v);
    }
}

fn accent(a: &mut Accent) {
    tones(&mut a.tones);
    a.weight = a.weight.map(|w| w.clamp(1, 1000));
    a.width
        .iter_mut()
        .for_each(|w| within(w, WIDTH[0], WIDTH[1]));
    a.slant.iter_mut().for_each(|s| within(s, 0.0, SLANT));
    within(&mut a.size, 0.3, 3.0);
    a.stuff.iter_mut().for_each(stuff);
}

fn back(b: &mut Back) {
    if rgb(&b.tone).is_none() {
        b.tone = Back::default().tone;
    }
    share(&mut b.alpha);
    share(&mut b.round);
    within(&mut b.pad, 0.0, 2.0);
}

fn spot(s: &mut Spot) {
    s.at.iter_mut().for_each(|v| within(v, -0.5, 1.5));
    within(&mut s.wide, 0.05, 3.0);
    within(&mut s.turn, -360.0, 360.0);
    s.lean.iter_mut().for_each(|v| within(v, -80.0, 80.0));
    within(&mut s.bend, -1.0, 1.0);
}

fn pose(p: &mut Pose) {
    for v in [&mut p.x, &mut p.y, &mut p.z, &mut p.apart] {
        within(v, -FAR, FAR);
    }
    for v in [&mut p.turn, &mut p.flip, &mut p.spin] {
        within(v, -3600.0, 3600.0);
    }
    for v in [&mut p.size, &mut p.wide, &mut p.tall, &mut p.room] {
        within(v, 0.0, 30.0);
    }
    within(&mut p.slant, -70.0, 70.0);
    within(&mut p.blur, 0.0, 4.0);
    within(&mut p.bold, -1.0, 1.0);
    within(&mut p.weight, -1000.0, 1000.0);
    within(&mut p.width, -WIDTH[1], WIDTH[1]);
    for v in [&mut p.alpha, &mut p.dust, &mut p.wrong, &mut p.chance] {
        share(v);
    }
    tone(&mut p.tone);
}

fn step(s: &mut Step) {
    within(&mut s.at, 0.0, 3600.0);
    within(&mut s.secs, 0.0, 30.0);
    within(&mut s.spread, 0.0, 30.0);
    pose(&mut s.to);
}

fn wave(w: &mut Wave) {
    let most = match w.what {
        What::X | What::Y | What::Z => FAR,
        What::Turn | What::Flip | What::Spin => 3600.0,
        What::Slant => 70.0,
        What::Size | What::Wide | What::Tall | What::Room | What::Blur => 4.0,
        What::Alpha | What::Bold => 1.0,
        What::Apart => 4.0,
        What::Weight => 1000.0,
        What::Width => WIDTH[1],
    };
    within(&mut w.much, -most, most);
    within(&mut w.secs, 0.05, 120.0);
    within(&mut w.lag, -4.0, 4.0);
}

fn behind(b: &mut Behind) {
    share(&mut b.dark);
    share(&mut b.soft);
    share(&mut b.back);
    share(&mut b.much);
    tone(&mut b.tone);
}

pub fn tidy(mut w: Words) -> Words {
    if w.text.chars().count() > MAX_CHARS {
        w.text = w.text.chars().take(MAX_CHARS).collect();
    }
    face(&mut w.face);
    ink(&mut w.ink);
    accent(&mut w.accent);
    back(&mut w.back);
    spot(&mut w.spot);
    pose(&mut w.from);
    w.steps.truncate(MAX_STEPS);
    w.steps.iter_mut().for_each(step);
    w.waves.truncate(MAX_WAVES);
    w.waves.iter_mut().for_each(wave);
    w.play.truncate(MAX_PLAYS);
    w.marks.truncate(MAX_MARKS);
    for m in &mut w.marks {
        tones(&mut m.tones);
        share(&mut m.shadow);
    }
    tones(&mut w.air.tones);
    finishes(&mut w.finish);
    share(&mut w.trail);
    let e = &mut w.echo;
    e.many = e.many.min(MAX_ECHOES);
    for v in [&mut e.x, &mut e.y, &mut e.z] {
        within(v, -FAR, FAR);
    }
    within(&mut e.lag, -2.0, 2.0);
    share(&mut e.fade);
    behind(&mut w.behind);
    w
}
