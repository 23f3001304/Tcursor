use super::draw::{pixels, source};
use super::stage::{ours, set, Shot, SHAPES};
use crate::export::looks::core::space::Mat;
use crate::export::looks::ink::kit::plain;
use crate::export::looks::ink::letters::block::{Align, Room};
use crate::export::looks::ink::pen::paint::hex;
use crate::export::looks::ink::pen::shapes::about;
use crate::export::looks::ink::pen::{Edge, Page, Pen};
use wgpu::naga::{front::wgsl, valid};

const STAYS: Mat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const RED: [f32; 3] = hex(0xff0000);

struct Paper {
    wide: usize,
    dots: Vec<u8>,
}

impl Paper {
    fn draw(out: (u32, u32), draw: impl FnOnce(&mut Pen)) -> Option<Paper> {
        let mut pen = Pen::new(Page::of([out.0 as f32, out.1 as f32], STAYS));
        draw(&mut pen);
        Some(Paper {
            wide: out.0 as usize,
            dots: pixels(&pen.done(), out)?,
        })
    }

    fn at(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * self.wide + x) * 4;
        self.dots[i..i + 4].try_into().unwrap()
    }

    // How much of the paper is covered, in pixels.
    fn covered(&self) -> f32 {
        self.dots.chunks(4).map(|p| p[3] as f32 / 255.0).sum()
    }

    // The box around everything that can be seen well: left, top, right, bottom.
    fn seen(&self) -> [usize; 4] {
        let dots = self.dots.chunks(4).enumerate().filter(|(_, p)| p[3] > 127);
        let fit = [usize::MAX, usize::MAX, 0, 0];
        dots.map(|(i, _)| [i % self.wide, i / self.wide])
            .fold(fit, |b, [x, y]| {
                [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)]
            })
    }
}

#[test]
fn the_shader_is_valid() {
    let module = wgsl::parse_str(&source()).unwrap_or_else(|e| panic!("{e}"));
    let mut check = valid::Validator::new(
        valid::ValidationFlags::all(),
        valid::Capabilities::default(),
    );
    check.validate(&module).unwrap();
    let names: Vec<&str> = module
        .entry_points
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert!(names.contains(&"vs_ink") && names.contains(&"fs_ink"));
}

#[test]
fn shapes_cover_exactly_what_they_should() {
    let near = |got: f32, want: f32| assert!((got - want).abs() < want * 0.006, "{got} {want}");
    let mid = [540.0, 540.0];
    let draw = |f: &dyn Fn(&mut Pen)| Paper::draw((1080, 1080), f).map(|p| p.covered());
    let Some(all) = draw(&|p| p.fill(about(mid, 300.5, 200.25), 0.0, RED)) else {
        return;
    };
    near(all, 300.5 * 200.25);
    let pi = std::f32::consts::PI;
    near(draw(&|p| p.dot(mid, 100.0, RED)).unwrap(), pi * 1e4);
    near(
        draw(&|p| p.ring(mid, 100.0, 20.0, RED)).unwrap(),
        pi * (110.0 * 110.0 - 90.0 * 90.0),
    );
    near(
        draw(&|p| p.arc(mid, 100.0, 0.25, 20.0, RED)).unwrap(),
        pi * (4000.0 / 4.0 + 100.0),
    );
    near(
        draw(&|p| p.line(&[[100.0, 100.0], [500.0, 400.0]], 10.0, RED)).unwrap(),
        5000.0 + pi * 25.0,
    );
    near(
        draw(&|p| p.corner([[100.0, 100.0], [500.0, 100.0], [100.0, 400.0]], RED)).unwrap(),
        60_000.0,
    );
    // Turned and scaled, the area only grows by the scale.
    let turned = draw(&|p| {
        p.shift(540.0, 540.0);
        p.turn(0.6);
        p.scale(2.0, 1.5);
        p.fill(about([0.0, 0.0], 200.0, 100.0), 0.0, RED);
    });
    near(turned.unwrap(), 60_000.0);
}

// Far away it must stay as light as it is from near, or a camera that flies back would see it flicker or go dark.
#[test]
fn patterned_paper_is_as_dense_from_far_as_from_near() {
    let pi = std::f32::consts::PI;
    let (dot, line) = (pi * 16.0 / 1600.0, 4.0 / 40.0);
    let forms = [
        (0.0, dot),
        (1.0, 2.0 * line - line * line),
        (2.0, line),
        (3.0, 0.0),
    ];
    for (form, want) in forms {
        let wide = if form == 0.0 { 8.0 } else { 4.0 };
        for by in [2.0, 1.0, 0.2, 0.05, 0.012] {
            let Some(p) = Paper::draw((1080, 1080), |p| {
                p.shift(540.0, 540.0);
                p.scale(by, by);
                p.paper([-1e5, -1e5, 1e5, 1e5], form, [40.0, wide], RED.into());
            }) else {
                return;
            };
            let got = p.covered() / (1080.0 * 1080.0);
            let ok = match form {
                3.0 => (0.02..0.09).contains(&got),
                _ => (got / want - 1.0).abs() < 0.3,
            };
            assert!(ok, "form {form} at {by}: {got}, not {want}");
        }
    }
}

#[test]
fn a_see_through_line_has_no_dark_joints() {
    let points: Vec<[f32; 2]> = (0..40)
        .map(|i| i as f32 / 39.0)
        .map(|q| [200.0 + q * 600.0, 500.0 + (q * 9.0).sin() * 120.0])
        .collect();
    let Some(p) = Paper::draw((1080, 1080), |p| {
        p.alpha = 0.5;
        p.line(&points, 24.0, RED);
    }) else {
        return;
    };
    let most = p.dots.chunks(4).map(|p| p[3]).max().unwrap();
    assert!((126..=130).contains(&most), "{most}");
}

#[test]
fn nothing_is_drawn_outside_of_a_clip() {
    let Some(p) = Paper::draw((1080, 1080), |p| {
        p.shift(540.0, 540.0);
        p.turn(0.5);
        p.within([-100.0, -50.0, 100.0, 50.0], 0.0);
        p.turn(-0.5);
        p.fill([-500.0, -500.0, 500.0, 500.0], 0.0, RED);
    }) else {
        return;
    };
    assert!((p.covered() - 20_000.0).abs() < 150.0, "{}", p.covered());
    assert_eq!(p.at(540, 540), [255, 0, 0, 255]);
    assert_eq!(p.at(540, 640)[3], 0);
}

#[test]
fn letters_are_as_large_as_they_were_measured() {
    let room = Room {
        wide: 1e6,
        high: 1e6,
        rows: 1,
    };
    for (size, out) in [
        (30.0, (1080, 1080)),
        (120.0, (540, 540)),
        (600.0, (1080, 1080)),
    ] {
        let mut cap = 0.0;
        let Some(p) = Paper::draw(out, |p| {
            let b = p.set("H", plain(760, 0.0, 1.0), size, room, Align::Middle);
            let [_, y0, _, y1] = b.text.signs[0].glyph.ink;
            cap = (y1 - y0) * size * p.page.k;
            p.write(&b, 540.0, 540.0, RED);
        }) else {
            return;
        };
        let [x0, y0, x1, y1] = p.seen();
        let mid = out.0 as f32 / 2.0;
        assert!((y1 as f32 - y0 as f32 - cap).abs() <= 1.0, "{size}: {cap}");
        assert!(((x0 + x1) as f32 / 2.0 - mid).abs() < 1.0 + size * 0.02);
        assert!(((y0 + y1) as f32 / 2.0 - mid).abs() < size * 0.12);
    }
}

#[test]
fn large_letters_have_sharp_corners() {
    let room = Room {
        wide: 1e6,
        high: 1e6,
        rows: 1,
    };
    let Some(p) = Paper::draw((1080, 1080), |p| {
        let b = p.set("H", plain(760, 0.0, 1.0), 600.0, room, Align::Middle);
        p.write(&b, 540.0, 540.0, RED);
    }) else {
        return;
    };
    let [x0, y0, x1, y1] = p.seen();
    for (x, y) in [
        (x0 + 1, y0 + 1),
        (x1 - 2, y0 + 1),
        (x0 + 1, y1 - 2),
        (x1 - 2, y1 - 2),
    ] {
        assert!(p.at(x, y)[3] > 200, "{x} {y}: {:?}", p.at(x, y));
    }
}

#[test]
fn an_outline_stands_around_the_letter_and_a_shadow_fades() {
    let room = Room {
        wide: 1e6,
        high: 1e6,
        rows: 1,
    };
    let draw = |e: Edge| {
        Paper::draw((1080, 1080), |p| {
            let b = p.set("I", plain(760, 0.0, 1.0), 400.0, room, Align::Middle);
            p.some(&b, 0..1, 540.0, 540.0, e, RED);
        })
    };
    let Some(line) = draw(Edge {
        outer: 8.0,
        inner: 0.0,
        soft: 0.0,
    }) else {
        return;
    };
    let [x0, y0, x1, y1] = line.seen();
    assert_eq!(line.at((x0 + x1) / 2, (y0 + y1) / 2)[3], 0);
    assert_eq!(line.at(x0 + 4, (y0 + y1) / 2)[3], 255);
    let soft = draw(Edge::soft(15.0)).unwrap();
    let row: Vec<u8> = (x0 - 40..x0 + 40).map(|x| soft.at(x, 540)[3]).collect();
    assert!(row.windows(2).all(|w| w[1] + 1 >= w[0]), "{row:?}");
    assert!(row[0] < 4 && row[79] > 150, "{row:?}");
}

#[test]
fn colours_are_never_brighter_than_their_opacity() {
    for e in ours() {
        let shot = Shot::of(&e.key, &set(e, None, None), SHAPES[0], e.secs * 0.5, e.secs);
        let Some(dots) = pixels(&shot.draw(), (480, 270)) else {
            return;
        };
        let fine = |p: &[u8]| p[..3].iter().all(|c| *c <= p[3].saturating_add(2));
        assert!(dots.chunks(4).all(fine), "{}", e.key);
    }
}
