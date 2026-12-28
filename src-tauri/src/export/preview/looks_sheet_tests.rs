use super::*;
use crate::edit::art::{self, Art, GRAPHIC};
use crate::edit::look::Look;
use crate::edit::words::{patched, Words};
use crate::export::looks::catalog::entry;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
struct Shot {
    name: String,
    at: u32,
    #[serde(default)]
    looks: Vec<Look>,
    // What the texts and graphics among the looks are, as a change of an empty one.
    #[serde(default)]
    texts: Vec<serde_json::Value>,
    #[serde(default)]
    plain: bool,
}

// A tool, not a check: draws the moments listed in a file through the preview, to be looked at.
#[test]
#[ignore]
fn draw_the_listed_moments() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
    let folder = PathBuf::from(var("TCURSOR_SHEET"));
    let list = std::fs::read(folder.join("shots.json")).expect("shots.json");
    let shots: Vec<Shot> = serde_json::from_slice(&list).expect("a list of moments");
    let out = folder.join("shots");
    std::fs::create_dir_all(&out).expect("the output folder");
    let paths = ProjectPaths { folder };
    let edge = std::env::var("TCURSOR_EDGE").map_or(PREVIEW_LONG_EDGE, |e| e.parse().unwrap());
    let platform = crate::platform::current();
    let first = crate::edit::seed::load_or_seed(&paths);
    let mut view =
        draft::DraftView::open(&paths, &first, edge, platform.system.as_ref()).expect("a view");
    let (w, h) = view.size();
    let mut took = Vec::new();
    for s in &shots {
        let mut doc = first.clone();
        for k in &s.looks {
            assert!(entry(&k.look).is_some(), "no look called {}", k.look);
        }
        doc.looks = s.looks.clone();
        for (k, change) in doc.looks.iter_mut().zip(&s.texts) {
            if k.look == GRAPHIC {
                let art = art::patched(&Art::default(), change);
                k.art = Some(Box::new(art.unwrap_or_else(|e| panic!("{}: {e}", s.name))));
                continue;
            }
            let words = patched(&Words::default(), change).unwrap_or_else(|e| panic!("{e}"));
            k.words = Some(Box::new(words));
        }
        if s.plain {
            doc.zooms.clear();
        }
        view.show(&doc);
        let t = std::time::Instant::now();
        let px = view.frame(s.at).expect("a frame");
        took.push((t.elapsed().as_millis(), s.name.clone()));
        let jpeg = jpeg_encode(&px, w, h).expect("a picture");
        std::fs::write(out.join(format!("{}.jpg", s.name)), jpeg).unwrap();
    }
    took.sort_unstable();
    eprintln!(
        "{} pictures, slowest: {:?}",
        took.len(),
        took.iter().rev().take(5).collect::<Vec<_>>()
    );
}

// A tool, not a check: exports the project it is given and says how long that took. A plan of the AI that
// waits there is accepted first.
#[test]
#[ignore]
fn export_the_given_project() {
    let folder = PathBuf::from(std::env::var("TCURSOR_SHEET").expect("set TCURSOR_SHEET"));
    crate::make::voice::keep::also(folder.join("own").join("voices"));
    let paths = ProjectPaths { folder };
    if let Some(plan) = crate::ai::director::desk::waiting::get(&paths) {
        let mut doc = crate::edit::seed::load_or_seed(&paths);
        let lost = crate::ai::director::draft::keep::replay(&mut doc, &plan, &[]);
        assert!(lost.is_empty(), "{lost:?}");
        doc.save(&paths.edit()).unwrap();
    }
    let platform = crate::platform::current();
    let t = std::time::Instant::now();
    crate::export::pipeline::exporter::export(
        &paths,
        crate::export::settings::ExportSettings::default(),
        platform.system.as_ref(),
        &Default::default(),
        |_| {},
    )
    .expect("an export");
    eprintln!("exported in {} ms", t.elapsed().as_millis());
}
