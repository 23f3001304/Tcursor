use super::*;

#[test]
fn somebody_in_the_webcam_is_there_once_the_webcam_is() {
    let Some(mut e) = GpuEngine::new(OUT.0, OUT.1) else {
        return;
    };
    let mut s = stage();
    let mut cam = solid(320, 180, [200, 120, 30, 255]);
    for y in 45..112 {
        for x in 80..160 {
            cam[(y * 320 + x) * 4..][..4].copy_from_slice(&GREEN);
        }
    }
    s.webcam(&cam, 320, 180);
    s.scene.camera = panel(420.0, 200.0, 160.0, 90.0, 1.0);
    let there = |px: &[u8]| {
        let inside = |i: usize| (420..580).contains(&(i % 640)) && (200..290).contains(&(i / 640));
        let all = px.chunks_exact(4).enumerate();
        all.filter(|(i, p)| inside(*i) && is_green(p)).count()
    };
    let one = drawn(&mut e, &s, &[black(json!({"object": "o2"}))], 3000);
    assert!(there(&one) < 60 && !is_dark(at(&one, 560, 210)));
    let rest = json!({"object": "o2", "rest": true});
    let rest = drawn(&mut e, &s, &[black(rest)], 3000);
    assert!(there(&rest) > 1100 && is_dark(at(&rest, 560, 210)) && is_dark(at(&rest, 256, 160)));
    // The webcam lies on the window, and so on an object there.
    s.scene.camera = panel(240.0, 120.0, 160.0, 90.0, 1.0);
    let one = drawn(&mut e, &s, &[black(json!({"object": "o1"}))], 3000);
    assert!(is_dark(at(&one, 220, 160)) && !is_dark(at(&one, 250, 130)));
}

// Somebody stands at the lower edge of the panel, as everybody in a webcam does.
#[test]
fn the_hole_of_an_object_ends_with_the_panel() {
    let Some(mut e) = GpuEngine::new(OUT.0, OUT.1) else {
        return;
    };
    let mut s = stage();
    s.webcam(&solid(320, 180, [240, 240, 240, 255]), 320, 180);
    s.scene.camera = panel(400.0, 100.0, 160.0, 90.0, 1.0);
    let form = Form::Box {
        rect: [0.25, 0.5, 0.5, 0.5],
        round: 0.0,
    };
    let there = Some(ShapeIn { form, there: 1.0 });
    let mut look = black(json!({"object": "o2", "rest": true}));
    let made =
        json!({"on": "picture", "come": 0.0, "go": 0.0, "parts": [{"pixels": {"gain": "0.5"}}]});
    look.made = serde_json::from_value(made).unwrap();
    let p = planned(&s, &[look], 3000, false).unwrap();
    let px = with(&s, &p, there, |f| shot(&mut e, f, Pixels::Bgra));
    assert!(at(&px, 480, 180)[0] > 200);
    for y in 190..200 {
        let (below, beside) = (at(&px, 480, y), at(&px, 360, y));
        assert!(
            below[1].abs_diff(beside[1]) < 4,
            "{y}: {below:?} {beside:?}"
        );
    }
}

#[test]
fn words_can_stand_behind_an_object() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let words =
        json!({"text": "MMMMMMMM", "size": 0.5, "behind": {"tone": "#0000ff", "much": 1.0}});
    let look = |only: Value| -> Look {
        let l = json!({"id": "w", "look": "free-text", "start_ms": 0, "end_ms": 9000, "words": words, "only": only});
        serde_json::from_value(l).unwrap()
    };
    let plain = shot(&mut e, &s.frame(), Pixels::Bgra);
    let front = drawn(&mut e, &s, &[look(Value::Null)], 4000);
    let behind = drawn(
        &mut e,
        &s,
        &[look(json!({"object": "o1", "rest": true}))],
        4000,
    );
    assert!(greens(&front) < 200, "{}", greens(&front));
    assert!(greens(&behind) + 700 > greens(&plain));
    assert!(same(&behind, &front, 20, 20));
}

#[test]
fn a_window_that_moves_for_one_object_leaves_the_rest_where_it_is() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let plain = shot(&mut e, &s.frame(), Pixels::Bgra);
    let turned = |only: Value| {
        let mut l = Given::look("tilt", FROM, 9000);
        l.only = serde_json::from_value(only).unwrap();
        l
    };
    let all = drawn(&mut e, &s, &[turned(Value::Null)], 4000);
    let one = drawn(&mut e, &s, &[turned(json!({"object": "o1"}))], 4000);
    let rest = drawn(
        &mut e,
        &s,
        &[turned(json!({"object": "o1", "rest": true}))],
        4000,
    );
    let corner = (70, 42);
    assert!(!same(&all, &plain, corner.0, corner.1));
    assert!(same(&one, &plain, corner.0, corner.1));
    assert!(same(&rest, &all, corner.0, corner.1));
    assert!(same(&rest, &plain, 256, 160));
}

#[test]
fn an_object_can_stay_while_the_clips_change() {
    let (mut s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let mut cut = Given::look("silk", FROM, FROM + 1000);
    cut.only = serde_json::from_value(json!({"object": "o1", "rest": true})).unwrap();
    let looks = [cut];
    let before = planned(&s, &looks, FROM, true).unwrap();
    with(&s, &before, the_box(), |f| e.hold(f)).unwrap();
    // The next clip is somewhere else: the object is not in it.
    let next = solid(FILM.0, FILM.1, [90, 40, 20, 255]);
    s.screen = (
        crate::export::color::bgra_to_nv12(&next, FILM.0, FILM.1),
        FILM.0,
        FILM.1,
    );
    let mut left = |ms: u32| {
        let p = planned(&s, &looks, ms, false).unwrap();
        greens(&with(&s, &p, None, |f| shot(&mut e, f, Pixels::Bgra)))
    };
    let (full, end) = (left(FROM + 500), left(FROM + 995));
    assert!(
        full > 12_500 && end < 300,
        "{full} in the middle, {end} at the end"
    );
}

#[test]
fn an_object_that_moves_away_leaves_a_plain_place() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let mut l = Given::look("close-up", FROM, 9000);
    l.only = serde_json::from_value(json!({"object": "o1"})).unwrap();
    let got = drawn(&mut e, &s, &[l], 5000);
    // Every point of its old place is the object itself, larger now, or the grey that was around it.
    let mut old = Vec::new();
    for y in 128..228 {
        for x in 194..318 {
            old.push(at(&got, x, y));
        }
    }
    let grey = |p: &[u8; 3]| p[0].abs_diff(p[1]) < 12 && p[1].abs_diff(p[2]) < 12;
    let strange = old.iter().filter(|p| !grey(p) && !is_greenish(*p)).count();
    assert!(strange < 60, "{strange} of {}", old.len());
    assert!(old.iter().any(grey));
}

fn drawing(only: Option<&str>, more: Value) -> Look {
    let mut pic = json!({"kind": "picture", "asset": "@screen", "x": 200, "y": 100, "h": 300});
    if let Some(o) = only {
        pic["only"] = o.into();
    }
    for (k, v) in more.as_object().into_iter().flatten() {
        pic[k] = v.clone();
    }
    let art = json!({"size": [1600, 900], "wide": 1.0, "parts": [
        {"kind": "box", "x": 0, "y": 0, "w": 1600, "h": 900, "fill": "#101080"}, pic,
    ]});
    let look = json!({"id": "g", "look": "graphic", "start_ms": 0, "end_ms": 9000, "art": art});
    serde_json::from_value(look).expect("a drawing")
}

#[test]
fn a_drawing_can_show_an_object_with_nothing_around_it() {
    let (s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    let mut of = |only, more| drawn(&mut e, &s, &[drawing(only, more)], 4000);
    let grey = |px: &[u8]| {
        let all = px.chunks_exact(4);
        all.filter(|p| p[0] > 100 && p[0].abs_diff(p[1]) < 8 && p[1].abs_diff(p[2]) < 8)
            .count()
    };
    let whole = of(None, json!({}));
    let alone = of(Some("o1"), json!({}));
    assert!(grey(&whole) > 4000 && grey(&alone) < 100);
    // It fills the box by itself, so it is larger than on the whole picture.
    assert!(greens(&alone) > greens(&whole) * 2);
    let lined = of(Some("o1"), json!({"line": "#ffffff", "thick": 12}));
    assert!(grey(&lined) > 400, "{}", grey(&lined));
    let nobody = of(Some("o9"), json!({}));
    assert_eq!(greens(&nobody), 0);
}

// A panel that ends within a row of points, and somebody in it who reaches down to its edge.
#[test]
fn the_last_row_of_the_panel_belongs_to_whatever_has_more_of_it() {
    let (mut s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    s.webcam(&solid(320, 180, [200, 200, 200, 255]), 320, 180);
    let form = Form::Box {
        rect: [0.25, 0.5, 0.5, 0.8],
        round: 0.0,
    };
    let whole = Some(ShapeIn { form, there: 1.0 });
    for (high, most) in [(90.85, true), (90.15, false)] {
        s.scene.camera = panel(400.0, 100.0, 160.0, high, 1.0);
        let plain = shot(&mut e, &s.frame(), Pixels::Bgra);
        let all = drawn(&mut e, &s, &[black(Value::Null)], 3000);
        let p = planned(&s, &[black(json!({"object": "o2"}))], 3000, false).unwrap();
        let one = with(&s, &p, whole.clone(), |f| shot(&mut e, f, Pixels::Bgra));
        let like = if most { &all } else { &plain };
        assert!(
            same(&one, like, 480, 190),
            "{high}: {:?}",
            at(&one, 480, 190)
        );
        assert!(same(&one, &all, 480, 180));
    }
}

// The window has moved away, but the panel has not: what is in it still ends there.
#[test]
fn a_hole_in_the_panel_ends_there_although_the_window_moved() {
    let (mut s, Some(mut e)) = (stage(), GpuEngine::new(OUT.0, OUT.1)) else {
        return;
    };
    s.webcam(&solid(320, 180, [240, 240, 240, 255]), 320, 180);
    s.scene.camera = panel(400.0, 100.0, 160.0, 90.0, 1.0);
    let mut tilt = Given::look("tilt", FROM, 9000);
    tilt.only = serde_json::from_value(json!({"object": "o1"})).unwrap();
    let mut dark = black(json!({"object": "o2", "rest": true}));
    let made =
        json!({"on": "picture", "come": 0.0, "go": 0.0, "parts": [{"pixels": {"gain": "0.5"}}]});
    dark.made = serde_json::from_value(made).unwrap();
    let form = Form::Box {
        rect: [0.25, 0.5, 0.5, 0.5],
        round: 0.0,
    };
    let whole = Some(ShapeIn { form, there: 1.0 });
    let p = planned(&s, &[tilt, dark], 4000, false).unwrap();
    let px = with(&s, &p, whole, |f| shot(&mut e, f, Pixels::Bgra));
    for y in 191..200 {
        let (below, beside) = (at(&px, 480, y), at(&px, 430, y));
        assert!(
            below[1].abs_diff(beside[1]) < 4,
            "{y}: {below:?} {beside:?}"
        );
    }
}
