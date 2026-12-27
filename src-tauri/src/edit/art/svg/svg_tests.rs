use super::*;
use crate::edit::art::part::kinds::{Fill, Kind};

const FACE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 800">
  <defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="tomato"/></linearGradient>
  <style>.eye{fill:#123456} #mouth{stroke:rgb(255,0,0);stroke-width:4;fill:none}</style></defs>
  <g id="head" transform="translate(100 50)" opacity=".5"><circle cx="100" cy="100" r="80" fill="url(#g)"/>
  <circle id="left" class="eye" cx="70" cy="80" r="10"/></g>
  <path id="mouth" d="M10 10 Q20 30 40 10"/>
  <rect id="arm" x="0" y="0" width="20" height="60" transform="rotate(45)"/>
  <text x="400" y="300" font-size="40" text-anchor="middle">Hello <tspan>you</tspan></text>
</svg>"##;

#[test]
fn a_drawing_comes_apart_into_parts_with_their_names() {
    let d = read(FACE).unwrap();
    assert_eq!(d.size, [800.0, 800.0]);
    let ids: Vec<&str> = d.parts.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["head", "mouth", "arm", ""]);
    let head = &d.parts[0];
    assert_eq!(head.alpha.as_ref().unwrap().fixed(), Some(0.5));
    let [skin, eye] = &head.parts[..] else {
        panic!("two parts")
    };
    assert_eq!(
        (skin.kind, skin.x.as_ref().unwrap().fixed()),
        (Kind::Oval, Some(120.0))
    );
    assert!(
        matches!(&skin.fill, Some(Fill::Many(s)) if s.tones == ["#ffffff", "#ff6347"] && s.turn == 90.0)
            || matches!(&skin.fill, Some(Fill::Many(s)) if s.tones == ["#fff", "#ff6347"] && s.turn == 90.0)
    );
    assert_eq!(eye.fill, Some(Fill::One("#123456".into())));
    let mouth = &d.parts[1];
    assert_eq!(
        (mouth.kind, mouth.line.as_str(), &mouth.fill),
        (Kind::Path, "#ff0000", &None)
    );
    assert_eq!(d.parts[2].kind, Kind::Path, "a turned box is an outline");
    assert_eq!(d.parts[3].text, "Hello\nyou");
}

#[test]
fn a_small_one_is_made_larger() {
    let d = read(r#"<svg width="24" height="24"><path d="M0 0h24v12z"/></svg>"#).unwrap();
    assert_eq!(d.size, [800.0, 800.0]);
}

#[test]
fn what_is_used_again_is_drawn_again_and_never_for_ever() {
    let d = read(
        r##"<svg><defs><circle id="c" r="5"/></defs><use href="#c" x="20"/><use href="#c"/></svg>"##,
    );
    assert_eq!(d.unwrap().parts.len(), 2);
    let round = r##"<svg><g id="a"><use href="#a"/><circle r="2"/></g></svg>"##;
    assert!(read(round).is_ok());
}

#[test]
fn a_hole_stays_a_hole() {
    let d = "M0 0H100V100H0ZM20 20H80V80H20Z";
    let svg = format!(r#"<svg><path fill-rule="evenodd" d="{d}"/></svg>"#);
    let drawn = read(&svg).unwrap();
    let o = crate::edit::art::shape::read::read(&drawn.parts[0].d).unwrap();
    let turn = |c: &crate::edit::art::shape::Contour| -> f32 {
        c.flat(1.0)
            .windows(2)
            .map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1])
            .sum()
    };
    assert!(turn(&o.0[0]) * turn(&o.0[1]) < 0.0);
}

#[test]
fn broken_files_are_told_and_never_break_anything() {
    for s in [
        "",
        "<svg",
        "<html/>",
        "<svg></svg>",
        "<svg><g></svg>",
        "<svg><path d='M'/></svg>",
    ] {
        assert!(read(s).is_err(), "{s}");
    }
    let mut seed = 3u32;
    for _ in 0..600 {
        let mut bytes = FACE.as_bytes().to_vec();
        for _ in 0..6 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let at = (seed >> 8) as usize % bytes.len();
            bytes[at] = b" <>/\"=#0-.a"[(seed >> 3) as usize % 11];
        }
        let _ = read(&String::from_utf8_lossy(&bytes));
    }
}

#[test]
fn colours_are_read_in_every_way_they_are_written() {
    use super::tones::colour;
    let is = |s: &str, hex: &str, much: f32| {
        let (tone, alpha) = colour(s).unwrap_or_else(|| panic!("{s}"));
        assert!(
            tone == hex && (alpha - much).abs() < 0.01,
            "{s}: {tone} {alpha}"
        );
    };
    is("#0000", "#000", 0.0);
    is("#ff880080", "#ff8800", 0.5);
    is("rgb(100%, 50%, 0%)", "#ff8000", 1.0);
    is("rgba(255, 128, 0, 50%)", "#ff8000", 0.5);
    is("rgb(255 128 0 / 0.25)", "#ff8000", 0.25);
    for odd in ["#\u{e9}\u{e9}a", "#12345\u{e9}", "rgb(1)", "#", "rgb("] {
        assert_eq!(colour(odd), None, "{odd}");
    }
}

#[test]
fn a_huge_one_is_made_to_fit_with_all_its_parts() {
    let d = read(
        r#"<svg viewBox="0 0 40000 20000"><rect x="20000" width="20000" height="20000"/></svg>"#,
    )
    .unwrap();
    assert_eq!(d.size, [8000.0, 4000.0]);
    let at = serde_json::to_value(&d.parts[0]).unwrap();
    assert_eq!(
        (&at["x"], &at["w"]),
        (&serde_json::json!(4000.0), &serde_json::json!(4000.0))
    );
}
