use super::super::tests::workspace;
use super::*;
use crate::ai::director::fixture;
use crate::ai::screen::Area;

#[test]
fn every_zoom_arrives_before_its_click_and_shows_what_it_hits() {
    let mut w = workspace();
    let zooms = w.quiet_zooms().unwrap();
    let clicks = w.take.clicks();
    assert!(!zooms.is_empty());
    let first = &zooms[0];
    let arrived = first.start_ms + first.zoom_in_ms;
    assert!(
        arrived < clicks[0].t_ms && first.end_ms > clicks[0].t_ms + 1_000,
        "{first:?}"
    );
    w.draft.zooms = zooms;
    for (z, s) in w.shots() {
        assert!(s.cuts.is_empty(), "{z:?} {:?}", s.cuts);
        for c in clicks
            .iter()
            .filter(|c| (z.start_ms + z.zoom_in_ms..z.end_ms).contains(&c.t_ms))
        {
            assert!(s.sees.has(c.x, c.y), "{z:?}");
        }
    }
}

#[test]
fn it_leaves_the_users_own_zooms_alone() {
    let mut w = workspace();
    let mine = w.quiet_zooms().unwrap().remove(0);
    w.draft.zooms = vec![mine.clone()];
    let more = w.quiet_zooms().unwrap();
    assert!(more
        .iter()
        .all(|z| z.end_ms <= mine.start_ms || z.start_ms >= mine.end_ms));
}

#[test]
fn a_recording_with_nothing_to_see_is_left_to_the_clicks_alone() {
    assert!(fixture::workspace().0.quiet_zooms().is_none());
}

#[test]
fn typing_keeps_the_zoom_where_it_is() {
    let mut w = workspace();
    w.take.typing = (6_000..9_000).step_by(200).collect();
    assert!(w.happening(0).unwrap().done >= 8_800);
    let on = |z: &Zoom| Area::to(0.0, z.start_ms as f32, 1.0, z.end_ms as f32);
    assert!(w
        .quiet_zooms()
        .unwrap()
        .iter()
        .any(|z| on(z).has(0.5, 9_500.0)));
}

// Zooms the given recording and says how long it took: TCURSOR_FOLDER=<project> ... --ignored --nocapture
#[test]
#[ignore]
fn zoom_the_given_recording() {
    let folder = std::env::var("TCURSOR_FOLDER")
        .expect("TCURSOR_FOLDER")
        .into();
    let paths = crate::session::paths::ProjectPaths { folder };
    let now = std::time::Instant::now();
    let mut w = Workspace::open(&paths).unwrap();
    let zooms = w.quiet_zooms().unwrap();
    println!("{} zooms in {:?}", zooms.len(), now.elapsed());
    for i in 0..w.take.clicks().len() {
        let h = w.happening(i).unwrap();
        let said = |t: &crate::ai::screen::Thing| {
            let a = t.at;
            format!(
                "{:?} {:.2} {:.2} {:.2} {:.2} {}",
                t.sort, a.x, a.y, a.w, a.h, t.name
            )
        };
        let changed: Vec<String> = h.changed.iter().map(said).collect();
        println!(
            "{} {:?} -> {changed:#?} {}",
            h.at,
            h.on.as_ref().map(said),
            h.done
        );
    }
    w.draft.zooms = zooms;
    for (z, s) in w.shots() {
        let a = s.sees;
        println!(
            "{:5}..{:5} x{:.2} sees {:.2} {:.2} {:.2} {:.2} cuts {:?}",
            z.start_ms, z.end_ms, z.scale, a.x, a.y, a.w, a.h, s.cuts
        );
    }
    w.draft.save(&paths.edit()).unwrap();
}
