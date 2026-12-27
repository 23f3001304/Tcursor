use super::super::super::place::{sub, Place, P3};
use super::super::tests::{near, still, Made};
use super::super::Model;
use serde_json::json;

// Where the first corner of the body is at a time of its clip.
fn at(m: &Model, t: f32) -> P3 {
    let all = m.things(Some(0), t, &still);
    all[0].place.put(all[0].mesh.points[0])
}

#[test]
fn a_part_that_is_moved_takes_along_what_hangs_on_it() {
    let m = Made::new().model();
    let up = |n: &str| (n == "base").then(|| Place::at([0.0, 5.0, 0.0]));
    near(
        m.things(None, 0.0, &up)[0].place.put([0.0; 3]),
        [1.0, 7.0, 0.0],
    );
    let odd = |_: &str| Some(Place::at([f32::NAN; 3]));
    near(
        m.things(None, 0.0, &odd)[0].place.put([0.0; 3]),
        [1.0, 2.0, 0.0],
    );
}

#[test]
fn a_clip_moves_in_steps_lines_or_curves_and_stops_at_its_ends() {
    let two = [0.0, 0.0, 0.0, 4.0, 0.0, 0.0];
    let mut m = Made::new();
    m.clip("translation", "LINEAR", &[1.0, 3.0], &two);
    let line = m.model();
    assert_eq!(
        (line.clips[0].name.as_str(), line.clips[0].secs),
        ("go", 3.0)
    );
    for (t, x) in [
        (0.0, 1.0),
        (1.5, 2.0),
        (3.0, 5.0),
        (99.0, 5.0),
        (f32::NAN, 1.0),
    ] {
        near(at(&line, t), [x, 0.0, 0.0]);
    }
    let mut m = Made::new();
    m.clip("translation", "STEP", &[1.0, 3.0], &two);
    near(at(&m.model(), 2.9), [1.0, 0.0, 0.0]);
    // A curve that stands still at both ends goes slowly at first.
    let mut m = Made::new();
    let curve = [
        [0.0; 3],
        [0.0; 3],
        [0.0; 3],
        [0.0; 3],
        [4.0, 0.0, 0.0],
        [0.0; 3],
    ]
    .concat();
    m.clip("translation", "CUBICSPLINE", &[1.0, 3.0], &curve);
    near(at(&m.model(), 2.0), [3.0, 0.0, 0.0]);
    near(at(&m.model(), 1.5), [1.0 + 4.0 * 0.15625, 0.0, 0.0]);
}

#[test]
fn a_turn_takes_the_shorter_way() {
    let (s, c) = std::f32::consts::FRAC_PI_4.sin_cos();
    let mut m = Made::new();
    m.clip(
        "rotation",
        "LINEAR",
        &[0.0, 1.0],
        &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -s, -c],
    );
    let t = &m.model().things(Some(0), 0.5, &still)[0];
    let half = std::f32::consts::FRAC_1_SQRT_2;
    near(
        sub(t.place.put([1.0, 0.0, 0.0]), t.place.put([0.0; 3])),
        [half, half, 0.0],
    );
}

#[test]
fn bones_bend_a_body() {
    let mut m = Made::new();
    let which = m.add(
        "VEC4",
        &[
            [0.0; 4],
            [0.0; 4],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
        ]
        .concat(),
    );
    let share = m.add(
        "VEC4",
        &[
            [1.0, 0.0, 0.0, 0.0],
            [0.0; 4],
            [1.0, 0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0],
        ]
        .concat(),
    );
    let own = &mut m.json["meshes"][0]["primitives"][0]["attributes"];
    own["JOINTS_0"] = which.into();
    own["WEIGHTS_0"] = share.into();
    m.json["skins"] = json!([{"joints": [2, 3]}]);
    m.json["nodes"][1]["skin"] = 0.into();
    let more = m.json["nodes"].as_array_mut().unwrap();
    more.extend([json!({"name": "still"}), json!({"name": "bone"})]);
    m.json["scenes"][0]["nodes"] = json!([0, 2, 3]);
    let up = |n: &str| (n == "bone").then(|| Place::at([0.0, 2.0, 0.0]));
    let t = &m.model().things(None, 0.0, &up)[0];
    let has = |p: P3| assert!(t.mesh.points.contains(&p), "{p:?} in {:?}", t.mesh.points);
    // One corner follows the bone, one goes half the way and two stay.
    [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 1.0, 1.0]]
        .into_iter()
        .for_each(has);
}
