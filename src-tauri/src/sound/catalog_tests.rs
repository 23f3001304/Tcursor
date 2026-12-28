use super::*;
use crate::sound::effects::{kit::Make, make};
use crate::sound::music;

fn made(e: &Entry, secs: f32, take: u32) -> crate::sound::dsp::stereo::Stereo {
    let m = Make {
        secs,
        pitch: 0.0,
        strength: 0.6,
        take,
    };
    make(&e.key, &m).unwrap_or_else(|| panic!("nothing makes {}", e.key))
}

#[test]
fn everything_in_the_list_can_be_made_and_stands_in_a_group() {
    assert_eq!(catalog().effects.len(), 28);
    for e in &catalog().effects {
        assert!(
            catalog().groups.iter().any(|g| g.key == e.group),
            "{}",
            e.key
        );
        assert!(e.least <= e.secs && e.secs <= e.most, "{}", e.key);
        assert!(made(e, e.secs, 0).peak() > 0.01, "{} is silent", e.key);
    }
}

#[test]
fn every_style_in_the_list_can_be_played_near_its_pace() {
    assert_eq!(catalog().styles.len(), music::style::styles().len());
    for s in &catalog().styles {
        let own = music::style::named(&s.key).unwrap();
        assert_eq!(own.pace.1 as u32, s.bpm, "{}", s.key);
    }
}

// The time at which a sound is strongest is what the editor lays on the movement.
#[test]
fn what_moves_is_strongest_where_the_list_says() {
    for e in catalog().effects.iter().filter(|e| e.hit > 0.2) {
        for take in 0..3 {
            let x = made(e, e.secs, take);
            let part = x.len() / 40;
            let loud = |k: usize| -> f32 {
                let of = k * part..(k + 1) * part;
                x.l[of.clone()].iter().chain(&x.r[of]).map(|v| v * v).sum()
            };
            let top = (0..40)
                .max_by(|a, b| loud(*a).total_cmp(&loud(*b)))
                .unwrap();
            let at = (top as f32 + 0.5) / 40.0;
            assert!(
                (at - e.hit).abs() < 0.13,
                "{} take {take}: {at} for {}",
                e.key,
                e.hit
            );
        }
    }
}

#[test]
fn the_shortest_and_the_longest_sound_start_and_end_in_silence() {
    for e in &catalog().effects {
        for secs in [e.least, e.most.min(6.0)] {
            let x = made(e, secs, 1);
            let n = x.len();
            assert!(
                (n as f32 / crate::sound::SR - secs).abs() < 0.001,
                "{}",
                e.key
            );
            for v in [x.l[0], x.r[0], x.l[n - 1], x.r[n - 1]] {
                assert!(v.abs() < 0.02, "{} jumps to {v}", e.key);
            }
            let mean = x.l.iter().sum::<f32>() / n as f32;
            assert!(mean.abs() < 0.01, "{} leans to {mean}", e.key);
            assert!(x.peak() < 0.9, "{} is too loud", e.key);
        }
    }
}

// How high a sound stands in each of 32 stretches, from 0 to 9. The editor draws its cards with it.
fn outline(x: &crate::sound::dsp::stereo::Stereo) -> String {
    let part = |k: usize| x.len() * k / 32..x.len() * (k + 1) / 32;
    let high = |k: usize| -> f32 {
        let (l, r) = (&x.l[part(k)], &x.r[part(k)]);
        l.iter().chain(r).fold(0.0, |a, v| a.max(v.abs()))
    };
    let of = |k: usize| ((high(k) / x.peak()).powf(0.7) * 9.0).round() as u32;
    (0..32)
        .map(|k| char::from_digit(of(k), 10).unwrap())
        .collect()
}

#[test]
fn the_pictures_in_the_list_are_the_sounds_themselves() {
    let mut wrong = Vec::new();
    let mut check = |key: &str, has: &str, is: String| {
        let near = |(a, b): (char, char)| (a as i32 - b as i32).abs() <= 1;
        if has.len() != is.len() || !has.chars().zip(is.chars()).all(near) {
            wrong.push(format!("{key} {is}"));
        }
    };
    for e in &catalog().effects {
        check(&e.key, &e.wave, outline(&made(e, e.secs, 0)));
    }
    for s in &catalog().styles {
        let ask = music::Ask {
            style: s.key.clone(),
            secs: 15.0,
            ..music::Ask::default()
        };
        check(&s.key, &s.wave, outline(&music::make(&ask).unwrap()));
    }
    assert!(
        wrong.is_empty(),
        "write these into the list:\n{}",
        wrong.join("\n")
    );
}
