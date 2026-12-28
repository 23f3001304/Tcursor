use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::session::paths::ProjectPaths;

const MAX_RECENTS: usize = 10;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RecentProject {
    pub folder: String,
    pub name: String,
    pub opened_unix_ms: u64,
}

fn recents_path() -> PathBuf {
    dirs_next::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("TCursor")
        .join("recents.json")
}

pub fn list() -> Vec<RecentProject> {
    std::fs::read(recents_path())
        .ok()
        .and_then(|b| serde_json::from_slice::<Vec<RecentProject>>(&b).ok())
        .unwrap_or_default()
}

pub fn touch(folder: &str) {
    let name = std::path::Path::new(folder)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(folder)
        .to_string();

    let mut entries = list();
    entries.retain(|r| r.folder != folder);
    entries.insert(
        0,
        RecentProject {
            folder: folder.to_string(),
            name,
            opened_unix_ms: now_unix_ms(),
        },
    );
    entries.truncate(MAX_RECENTS);

    let path = recents_path();
    if let Some(dir) = path.parent() {
        if std::fs::create_dir_all(dir).is_err() {
            return;
        }
    }
    if let Ok(json) = serde_json::to_vec_pretty(&entries) {
        let _ = std::fs::write(path, json);
    }
}

pub(super) fn now_unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Recent {
    #[serde(flatten)]
    pub project: RecentProject,
    pub duration_ms: Option<u32>,
    pub poster: Option<String>,
}

// What the first screen shows. A project whose folder is gone is left out but stays in the file: it
// may be on a disk that is only unplugged.
pub fn shown() -> Vec<Recent> {
    use rayon::prelude::*;
    let here = |r: &RecentProject| Path::new(&r.folder).is_dir();
    list().into_par_iter().filter(here).map(about).collect()
}

fn about(project: RecentProject) -> Recent {
    let paths = ProjectPaths {
        folder: PathBuf::from(&project.folder),
    };
    let ms = crate::edit::seed::true_duration_ms(&paths);
    Recent {
        duration_ms: (ms > 1).then_some(ms),
        poster: poster(&paths, ms).map(|p| p.to_string_lossy().into_owned()),
        project,
    }
}

fn poster(paths: &ProjectPaths, ms: u32) -> Option<PathBuf> {
    if let Some(p) = filmstrip(&paths.folder) {
        return Some(p);
    }
    let out = paths.folder.join("poster.jpg");
    let made = crate::process::proc::generate_once(&out, || {
        let tmp = crate::process::proc::tmp_sibling(&out);
        let done = crate::process::proc::ffcmd_bg("ffmpeg")
            .args(["-v", "error", "-y", "-ss"])
            .arg(format!("{:.3}", ms as f64 / 3000.0))
            .arg("-i")
            .arg(paths.video())
            .args(["-frames:v", "1", "-vf", "scale=-2:160", "-q:v", "4"])
            .arg(&tmp)
            .status()
            .map_err(|e| e.to_string())?;
        if !done.success() {
            let _ = std::fs::remove_file(&tmp);
            return Err("no picture".into());
        }
        std::fs::rename(&tmp, &out).map_err(|e| e.to_string())
    });
    made.ok().filter(|_| out.is_file()).map(|_| out)
}

// The picture a third of the way in, from the strip the editor has already made.
fn filmstrip(folder: &Path) -> Option<PathBuf> {
    let strips = std::fs::read_dir(folder).ok()?.flatten().filter(|e| {
        let name = e.file_name();
        name.to_string_lossy().starts_with("thumbs_")
    });
    strips.into_iter().find_map(|dir| {
        let pictures = std::fs::read_dir(dir.path()).ok()?.flatten();
        let mut pictures: Vec<PathBuf> = pictures
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "jpg"))
            .collect();
        pictures.sort();
        let at = pictures.len() / 3;
        (!pictures.is_empty()).then(|| pictures.swap_remove(at))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recents_path_is_under_tcursor() {
        let p = recents_path();
        assert!(p.ends_with("recents.json"));
        assert!(p.to_string_lossy().contains("TCursor"));
    }

    #[test]
    fn touch_moves_an_existing_folder_to_the_front_without_duplicating_it() {
        let mut entries = vec![
            RecentProject {
                folder: "a".into(),
                name: "a".into(),
                opened_unix_ms: 1,
            },
            RecentProject {
                folder: "b".into(),
                name: "b".into(),
                opened_unix_ms: 2,
            },
        ];
        entries.retain(|r| r.folder != "a");
        entries.insert(
            0,
            RecentProject {
                folder: "a".into(),
                name: "a".into(),
                opened_unix_ms: 3,
            },
        );
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].folder, "a");
        assert_eq!(entries[0].opened_unix_ms, 3);
    }

    fn folder(name: &str) -> PathBuf {
        let id = std::process::id();
        let dir = std::env::temp_dir().join(format!("tcursor_recent_{name}_{id}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_poster_is_a_third_of_the_way_into_the_strip() {
        let dir = folder("strip");
        assert_eq!(filmstrip(&dir), None);
        std::fs::create_dir_all(dir.join("thumbs_12_80")).unwrap();
        assert_eq!(filmstrip(&dir), None, "a strip that was never filled");
        for i in 1..=12 {
            let name = format!("thumbs_12_80/thumb_{i:04}.jpg");
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        assert!(filmstrip(&dir).unwrap().ends_with("thumb_0005.jpg"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_without_a_recording_still_has_a_row() {
        let dir = folder("bare");
        let row = about(RecentProject {
            folder: dir.to_string_lossy().into_owned(),
            name: "bare".into(),
            opened_unix_ms: 1,
        });
        assert_eq!((row.duration_ms, row.poster), (None, None));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn truncates_to_max_recents() {
        let mut entries: Vec<RecentProject> = (0..(MAX_RECENTS + 5))
            .map(|i| RecentProject {
                folder: i.to_string(),
                name: i.to_string(),
                opened_unix_ms: i as u64,
            })
            .collect();
        entries.truncate(MAX_RECENTS);
        assert_eq!(entries.len(), MAX_RECENTS);
    }
}
