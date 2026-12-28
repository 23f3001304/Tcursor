use crate::edit::model::EditDoc;
use crate::edit::ops::api::{self, EditOp};
use crate::edit::seed::try_load_or_seed;
use crate::events::model::{EventLog, ScreenInfo};
use crate::process::proc::ffcmd;
use crate::session::paths::ProjectPaths;
use crate::session::project::manifest::ProjectManifest;
use std::path::Path;
use std::process::Stdio;

const SIZE: [u32; 2] = [1920, 1080];
const FIRST_MS: u32 = 5_000;

// One empty second. It is a video like every other one, so nothing else has to know that this project has none.
fn empty_second(to: &Path) -> Result<(), String> {
    let [w, h] = SIZE;
    let done = ffcmd("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg(format!("color=c=0xf4f1ea:s={w}x{h}:r=30:d=1"))
        .args(["-c:v", "libx264", "-pix_fmt", "yuv420p"])
        .arg(to)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| e.to_string())?;
    done.success()
        .then_some(())
        .ok_or_else(|| "The new film could not be made.".into())
}

// INVARIANT: the empty second is in no clip, so nobody ever sees it: the film begins with a scene.
fn only_a_scene(doc: &mut EditDoc) {
    let recorded = doc.clip_ms;
    doc.zooms.clear();
    api::apply(
        doc,
        EditOp::AddScene {
            at_ms: Some(0),
            ms: FIRST_MS,
        },
    );
    doc.clips.retain(|c| c.src_in_ms >= recorded);
}

// A film without a recording: words, graphics and what the user adds.
pub fn blank(folder: &Path) -> Result<(), String> {
    let paths = ProjectPaths {
        folder: folder.to_path_buf(),
    };
    let told = |e: std::io::Error| e.to_string();
    paths.ensure().map_err(told)?;
    empty_second(&paths.video())?;
    let [w, h] = SIZE;
    let manifest = ProjectManifest::new(w, h);
    let log = EventLog {
        started_unix_ms: manifest.created_unix_ms,
        screen: ScreenInfo {
            w,
            h,
            origin_x: 0,
            origin_y: 0,
        },
        events: Vec::new(),
    };
    log.save(&paths.events()).map_err(told)?;
    manifest.save(&paths.manifest()).map_err(told)?;
    let mut doc = try_load_or_seed(&paths)?;
    only_a_scene(&mut doc);
    doc.save(&paths.edit()).map_err(told)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::seed::true_duration_ms;
    use crate::export::remap::TimeMap;

    #[test]
    fn a_new_film_is_one_scene_and_never_shows_the_empty_second() {
        let folder = std::env::temp_dir().join(format!("tc-blank-{}", std::process::id()));
        blank(&folder).unwrap();
        let paths = ProjectPaths { folder };
        let doc = EditDoc::load(&paths.edit()).unwrap();
        assert_eq!(doc.clips.len(), 1);
        assert!(doc.only_scenes() && doc.zooms.is_empty());
        let map = TimeMap::of(&doc, true_duration_ms(&paths));
        assert_eq!(map.out_dur_ms(), FIRST_MS);
        assert!(map.segments().iter().all(|s| map.is_scene(s)));
        std::fs::remove_dir_all(&paths.folder).unwrap();
    }
}
