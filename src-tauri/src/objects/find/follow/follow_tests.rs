use super::*;

const W: i32 = 320;
const H: i32 = 200;

// A long page with lines of words, a card on it, and a bar on top that never moves.
struct Page {
    down: i32,
    // The number shown on the card.
    says: i32,
    card: bool,
}

fn noise(x: i32, y: i32) -> i32 {
    let mix = |n: u32, by: u32| (n ^ (n >> 15)).wrapping_mul(by);
    let n = mix(x as u32 + 1, 0x85eb_ca6b).wrapping_add(y as u32);
    (mix(mix(n, 0xc2b2_ae35), 0x27d4_eb2f) >> 24) as i32
}

impl Page {
    fn at(down: i32) -> Page {
        Page {
            down,
            says: 0,
            card: true,
        }
    }

    fn drawn(&self) -> Vec<u8> {
        let one = |x: i32, y: i32| {
            if y < 20 {
                return if noise(x / 3, y / 5) > 140 { 30 } else { 220 };
            }
            let y = y + self.down;
            // The card is 120 by 60 at 100, 90 of the page.
            if self.card && (100..220).contains(&x) && (90..150).contains(&y) {
                let line = (y - 90) / 8;
                let word = noise((x - 100) / 3, line + self.says * 50) > 128;
                return if (y - 90) % 8 < 5 && word { 40 } else { 120 };
            }
            let word = noise(x / 3, y / 9 + 1000) > 150;
            if y % 9 < 5 && word {
                60
            } else {
                250
            }
        };
        let all = (0..H).flat_map(|y| (0..W).map(move |x| (x, y)));
        all.map(|(x, y)| one(x, y) as u8).collect()
    }
}

fn grey(px: &[u8]) -> Grey<'_> {
    Grey { px, w: W, h: H }
}

fn follower(p: &Page) -> Follower {
    let rect = [100.0 / 320.0, 90.0 / 200.0, 120.0 / 320.0, 60.0 / 200.0];
    Follower::new(grey(&p.drawn()), rect)
}

#[test]
fn it_goes_along_when_the_page_scrolls() {
    let mut f = follower(&Page::at(0));
    let mut down = 0;
    for step in [1, 7, 23, 40, -12, 0, 5] {
        down += step;
        assert_eq!(
            f.next(grey(&Page::at(down).drawn())),
            Some((100, 90 - down))
        );
    }
}

#[test]
fn it_comes_back_after_it_was_scrolled_out_of_the_picture() {
    let mut f = follower(&Page::at(0));
    for step in 1..=6 {
        let at = f.next(grey(&Page::at(step * 30).drawn()));
        let there = 90 - step * 30 + 60 > 0;
        assert_eq!(at, there.then_some((100, 90 - step * 30)), "{step}");
    }
    let back = f.next(grey(&Page::at(35).drawn()));
    assert_eq!(back, Some((100, 55)));
}

#[test]
fn it_stays_when_only_what_it_shows_has_changed() {
    let mut f = follower(&Page::at(0));
    let mut p = Page::at(0);
    for says in 1..5 {
        p.says = says;
        assert_eq!(f.next(grey(&p.drawn())), Some((100, 90)));
    }
    // And it can still be followed, looking as it does now.
    p.down = 18;
    assert_eq!(f.next(grey(&p.drawn())), Some((100, 72)));
}

#[test]
fn a_plain_box_goes_along_with_what_is_around_it() {
    let plain = |down: i32| {
        let mut px = Page {
            card: false,
            ..Page::at(down)
        }
        .drawn();
        for y in 90..150 {
            for x in 100..220 {
                let y = y - down;
                if (20..H).contains(&y) {
                    px[(y * W + x) as usize] = 90;
                }
            }
        }
        px
    };
    let rect = [101.0 / 320.0, 91.0 / 200.0, 118.0 / 320.0, 58.0 / 200.0];
    let mut f = Follower::new(grey(&plain(0)), rect);
    assert_eq!(f.next(grey(&plain(14))), Some((101, 77)));
    assert_eq!(f.next(grey(&plain(33))), Some((101, 58)));
}

#[test]
fn noise_of_a_film_does_not_move_it() {
    let mut f = follower(&Page::at(0));
    for n in 0..5 {
        let mut px = Page::at(0).drawn();
        for (i, v) in px.iter_mut().enumerate() {
            let d = noise(i as i32, n) % 17 - 8;
            *v = (*v as i32 + d).clamp(0, 255) as u8;
        }
        assert_eq!(f.next(grey(&px)), Some((100, 90)));
    }
}
