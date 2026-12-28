use super::*;
use crate::edit::made::recipes::{ready, Ready};
use crate::edit::made::{self, Made, On};
use crate::export::gpu::frame::FrameEngine;
use crate::export::looks::made::time::flash::{Guard, MOST};
use crate::export::looks::plan::given::ALL_MS;
use crate::export::looks::plan::told::Moment;
use crate::export::looks::plan::Plan;

fn with(plan: &Plan) -> LooksIn<'_> {
    LooksIn {
        plan,
        on_window: &[],
        after: &[],
        stills: &[],
        shapes: &[],
        cuts: &[],
    }
}

fn with_made(made: Made, from: u32, to: u32) -> Look {
    let mut look = Given::look(made.on.look(), from, to);
    look.made = Some(Box::new(made));
    look
}

// What comes on slowly must begin and end with the picture as it is.
#[test]
fn ready_made_effects_come_and_go_without_a_jump() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let plain = shot(&mut e, &s.frame(), Pixels::Bgra);
    let slow =
        |r: &&Ready| r.made.on != On::Cut && r.words.is_none() && r.made.come.min(r.made.go) > 0.1;
    let mut bad = Vec::new();
    for r in ready().all.iter().filter(slow) {
        let len = (r.secs * 1000.0) as u32;
        let look = with_made(r.made.clone(), FROM, FROM + len);
        let mut at = |ms| apart(&drawn(&mut e, &s, std::slice::from_ref(&look), ms), &plain);
        let (first, last) = (at(FROM), at(FROM + len - 1));
        if first > 2.5 || last > 2.5 {
            bad.push(format!("{}: in {first:.2}, out {last:.2}", r.key));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// Large films keep smaller copies of what was. They have to lie exactly over the picture as it is now.
#[test]
fn a_picture_from_before_lies_where_it_was_at_every_size() {
    for (w, h) in [(320, 180), (1920, 1080), (720, 1280)] {
        let mut s = Stage::new(w, h, [120, 90, 60, 255], (stripes(256, 144), 256, 144));
        s.scene.screen = panel(
            w as f32 * 0.1,
            h as f32 * 0.1,
            w as f32 * 0.8,
            h as f32 * 0.8,
            1.0,
        );
        let Some(mut e) = GpuEngine::new(w, h) else {
            return;
        };
        let plain = shot(&mut e, &s.frame(), Pixels::Bgra);
        let before = serde_json::json!({
            "past": 1, "come": 0, "go": 0, "parts": [{"pixels": {"ago": "0.3", "show": "1"}}]
        });
        let made = made::patched(&Made::default(), &before).unwrap();
        let look = [with_made(made, FROM, 6000)];
        let given = Given::new(&s.scene, (w, h), (256, 144));
        let mut last = Vec::new();
        for ms in (0..40).map(|i| FROM + i * 17) {
            let plan = plan(&given.at(ms), &look, false);
            let mut f = s.frame();
            f.looks = plan.as_ref().map(with);
            last = shot(&mut e, &f, Pixels::Bgra);
        }
        let off = apart(&last, &plain);
        assert!(off < 2.0, "{w} x {h}: {off}");
    }
}

// How light each quarter of the picture is, as the eye counts it.
fn light(px: &[u8]) -> [f32; 4] {
    let mut sum = [0.0; 4];
    let (w, h) = (OUT.0 as usize, OUT.1 as usize);
    let of = |v: u8| (v as f32 / 255.0).powf(2.2);
    for (i, p) in px.chunks_exact(4).enumerate() {
        let quarter = i / w * 2 / h * 2 + i % w * 2 / w;
        sum[quarter] += 0.0722 * of(p[0]) + 0.7152 * of(p[1]) + 0.2126 * of(p[2]);
    }
    sum.map(|v| v * 4.0 / (w * h) as f32)
}

// Turns of the light by a tenth or more, against the way it went before, with the time of each.
fn turns(of: impl Iterator<Item = (u32, f32)>) -> Vec<u32> {
    let (mut all, mut way, mut far) = (Vec::new(), 0.0f32, None::<f32>);
    for (ms, v) in of {
        let last = *far.get_or_insert(v);
        let by = v - last;
        if by * way > 0.0 {
            far = Some(v);
        } else if by.abs() >= 0.1 && v.min(last) < 0.8 {
            all.push(ms);
            (way, far) = (by.signum(), Some(v));
        }
    }
    all
}

// The light of every quarter in every frame of these looks.
fn seen(e: &mut GpuEngine, s: &Stage, looks: &[Look]) -> Vec<(u32, [f32; 4])> {
    let guard = Guard::of(looks, ALL_MS, OUT.0 as f32 / OUT.1 as f32);
    let given = Given::new(&s.scene, OUT, (256, 144));
    let frames = (0..).map(|i| looks[0].start_ms + i * 50 / 3);
    let over = looks[looks.len() - 1].end_ms;
    let mut one = |ms: u32| {
        let at = Moment {
            guard: &guard,
            ..given.at(ms)
        };
        let plan = plan(&at, looks, false).expect("something to draw");
        let mut f = s.frame();
        f.looks = Some(with(&plan));
        light(&shot(e, &f, Pixels::Bgra))
    };
    let all = frames.take_while(|ms| *ms < over);
    all.map(|ms| (ms, one(ms))).collect()
}

// The most flashes a quarter of the picture has within a second: lighter and darker again.
fn flashes(seen: &[(u32, [f32; 4])]) -> usize {
    let most = |quarter: usize| {
        let all = turns(seen.iter().map(|(ms, l)| (*ms, l[quarter])));
        let within = |from: &u32| {
            all.iter()
                .filter(|t| (*from..from + 1000).contains(t))
                .count()
                / 2
        };
        all.iter().map(within).max().unwrap_or(0)
    };
    (0..4).map(most).max().unwrap_or(0)
}

// The drawn pictures are measured, on the same plain clip before and after, so that only the effect counts. One that
// says how it flashes is held back however often it comes, the others have to keep to the rule within one change.
#[test]
fn no_ready_made_change_over_flashes_too_often() {
    let grey = (solid(256, 144, [200, 200, 200, 255]), 256, 144);
    let mut s = Stage::new(OUT.0, OUT.1, [200, 200, 200, 255], grey);
    s.scene.screen = stage().scene.screen;
    let Some(mut e) = GpuEngine::new(OUT.0, OUT.1) else {
        return;
    };
    let nothing = Plan::default();
    let mut left = s.frame();
    left.looks = Some(with(&nothing));
    e.hold(&left).expect("the picture they leave");
    let mut bad = Vec::new();
    let here = |r: &&Ready| r.words.is_none() && (r.made.on == On::Cut || r.made.flashes());
    for r in ready().all.iter().filter(here) {
        let len = (r.secs * 1000.0) as u32;
        for end in [false, true] {
            let mut made = r.made.clone();
            if end {
                made.knobs.iter_mut().for_each(|k| k.at = k.to);
            }
            let each = |i: u32| with_made(made.clone(), FROM + i * len, FROM + (i + 1) * len);
            let often = if made.flashes() {
                1000u32.div_ceil(len) + 1
            } else {
                1
            };
            let looks: Vec<Look> = (0..often).map(each).collect();
            let many = flashes(&seen(&mut e, &s, &looks));
            if many > MOST {
                bad.push(format!("{}, sliders at the end {end}: {many}", r.key));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
