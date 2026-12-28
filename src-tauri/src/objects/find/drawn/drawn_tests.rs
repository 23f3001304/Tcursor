use super::*;
use crate::objects::fake::{ball, H, W};
use crate::objects::film::ShapeFilm;
use crate::objects::find::Mask;

// Sees what is red, and counts how often it was asked.
struct Red(usize);

const COARSE: (usize, usize) = (80, 45);

impl Eyes for Red {
    fn look(&mut self, rgb: &[u8], _: bool) -> Result<Told, String> {
        self.0 += 1;
        let (w, h) = COARSE;
        let red = |x: usize, y: usize| (rgb[(y * W + x) * 3 + 1] < 70) as usize;
        let cell = |i: usize| {
            let (x, y) = (i % w * 4, i / w * 4);
            let all = (0..16).map(|k| red(x + k % 4, y + k / 4)).sum::<usize>();
            (all * 255 / 16) as u8
        };
        let px: Vec<u8> = (0..w * h).map(cell).collect();
        Ok(match px.iter().any(|v| *v > 127) {
            true => Told::There(Mask { w, h, px }),
            false => Told::Nothing,
        })
    }
}

type At = Option<(f32, f32)>;

// Shows it 60 pictures, 30 in a second, and gives back how often it looked and where it says the ball is.
fn followed(name: &str, every: bool, at: impl Fn(usize) -> At) -> (usize, Vec<At>) {
    let name = format!("tcursor-drawn-{name}-{}.shape", std::process::id());
    let to = std::env::temp_dir().join(name);
    let mut out = Writer::new(&to, (W as u32, H as u32), 0).unwrap();
    let (mut eyes, watch) = (Red(0), Watch::default());
    let ms = |i: usize| (i * 1000 / 30) as u32;
    let mut by = Drawn::new(&mut eyes, &mut out, &watch, (W, H), every);
    by.begin(0, &ball(at(0))).unwrap();
    (1..60).for_each(|i| by.next(ms(i), &ball(at(i))).unwrap());
    by.end().unwrap();
    out.done(2000).unwrap();
    let mut film = ShapeFilm::open(&to).unwrap();
    let mut middle = |i: usize| {
        let nth = film.nth(ms(i) + 5)?;
        let Some(Seen::Sheet(px)) = film.picture(nth) else {
            return None;
        };
        let on = (0..px.len()).filter(|i| px[*i] > 127);
        let sum = on.fold((0.0, 0.0, 0.0), |s, i| {
            (
                s.0 + (i % W) as f32 + 0.5,
                s.1 + (i / W) as f32 + 0.5,
                s.2 + 1.0,
            )
        });
        Some((sum.0 / sum.2, sum.1 / sum.2))
    };
    let all = (0..60).map(&mut middle).collect();
    let _ = std::fs::remove_file(&to);
    (eyes.0, all)
}

fn all_right(got: &[At], at: impl Fn(usize) -> At) {
    for (i, got) in got.iter().enumerate() {
        match (got, at(i)) {
            (Some(a), Some(b)) => {
                let far = (a.0 - b.0).hypot(a.1 - b.1);
                assert!(far < 1.0, "picture {i}: {a:?}, not {b:?}");
            }
            (a, b) => assert_eq!(*a, b, "picture {i}"),
        }
    }
}

#[test]
fn a_calm_way_needs_few_looks() {
    let at = |i: usize| {
        let t = i as f32 / 59.0;
        Some((50.0 + 200.0 * t * t, 90.0 + 30.0 * (t * 6.0).sin()))
    };
    let (looks, got) = followed("calm", false, at);
    all_right(&got, at);
    assert!((8..18).contains(&looks), "{looks} looks");
    let (looks, got) = followed("every", true, at);
    all_right(&got, at);
    assert_eq!(looks, 60);
}

#[test]
fn one_that_goes_and_comes_back_elsewhere_is_right_in_every_picture() {
    let at = |i: usize| match i {
        0..=21 => Some((60.0 + i as f32, 60.0)),
        22..=40 => None,
        _ => Some((250.0 - i as f32, 120.0)),
    };
    let (looks, got) = followed("back", false, at);
    all_right(&got, at);
    assert!(looks < 34, "{looks} looks");
}

#[test]
fn pictures_that_stay_belong_to_the_one_before() {
    let to = std::env::temp_dir().join(format!("tcursor-still-{}.shape", std::process::id()));
    let mut out = Writer::new(&to, (W as u32, H as u32), 0).unwrap();
    let (mut eyes, watch) = (Red(0), Watch::default());
    let pic = |x: f32| ball(Some((x, 90.0)));
    // Backwards, as from the picture that was clicked to the first.
    let mut by = Drawn::new(&mut eyes, &mut out, &watch, (W, H), false);
    by.begin(500, &pic(100.0)).unwrap();
    by.still(480);
    by.next(460, &pic(98.0)).unwrap();
    by.still(440);
    by.still(400);
    by.end().unwrap();
    out.done(600).unwrap();
    let film = ShapeFilm::open(&to).unwrap();
    assert_eq!(
        (film.nth(399), film.nth(401), film.nth(479)),
        (None, Some(0), Some(0))
    );
    assert_eq!((film.nth(481), film.many()), (Some(1), 2));
    let _ = std::fs::remove_file(&to);
}
