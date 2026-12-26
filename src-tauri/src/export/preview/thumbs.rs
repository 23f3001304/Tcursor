use crate::process::proc::ffcmd_bg;
use crate::session::paths::ProjectPaths;
use std::path::PathBuf;

pub(crate) const COUNT_BY_LENGTH: u32 = 0;
pub(crate) const FILMSTRIP_HEIGHT: u32 = 80;
const MS_PER_THUMB: u32 = 2000;

pub(crate) fn thumbs_spec(count: u32, height: u32, clip_ms: u32) -> (u32, u32, String) {
    let n = match count {
        COUNT_BY_LENGTH => (clip_ms.saturating_add(MS_PER_THUMB / 2) / MS_PER_THUMB).clamp(12, 120),
        n => n.clamp(8, 120),
    };
    let h = height.clamp(16, 240) / 2 * 2;
    (n, h, format!("thumbs_{n}_{h}"))
}

#[tauri::command]
pub async fn ensure_thumbs(folder: String, count: u32, height: u32) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || ensure_thumbs_blocking(folder, count, height))
        .await
        .map_err(|e| e.to_string())?
}

// The recorder stores a whole picture every second, plenty for the strip of a long recording.
const LONG_MS: u32 = 60_000;

pub(crate) fn ensure_thumbs_blocking(
    folder: String,
    count: u32,
    height: u32,
) -> Result<Vec<String>, String> {
    let paths = ProjectPaths {
        folder: PathBuf::from(&folder),
    };
    let clip_ms = crate::edit::seed::true_duration_ms(&paths);
    let (n, h, dir_name) = thumbs_spec(count, height, clip_ms);
    let dir = paths.folder.join(dir_name);
    crate::process::proc::generate_once(&dir.join("thumb_0001.jpg"), || {
        let tmp = crate::process::proc::tmp_sibling(&dir);
        std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        let dur = (clip_ms as f64 / 1000.0).max(0.1);
        let proxy = paths.folder.join("preview_720_rt.mp4");
        let from_proxy = proxy.exists();
        let src = if from_proxy { proxy } else { paths.video() };
        let mut cmd = ffcmd_bg("ffmpeg");
        cmd.args(["-v", "error", "-y"]);
        if from_proxy || clip_ms > LONG_MS {
            cmd.args(["-skip_frame", "nokey"]);
        }
        let status = cmd
            .arg("-i")
            .arg(&src)
            .args([
                "-vf",
                &format!("fps={n}/{dur:.3},scale=-2:{h}"),
                "-q:v",
                "4",
            ])
            .arg(tmp.join("thumb_%04d.jpg"))
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err("thumbnail extraction failed".into());
        }
        // A folder without a first picture is what a stopped run left behind.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::rename(&tmp, &dir).map_err(|e| e.to_string())
    })?;
    let files = (1..=n)
        .map(|i| dir.join(format!("thumb_{i:04}.jpg")))
        .take_while(|p| p.exists())
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    Ok(fill_to(files, n))
}

fn fill_to(mut files: Vec<String>, n: u32) -> Vec<String> {
    if let Some(last) = files.last().cloned() {
        files.resize(n as usize, last);
    }
    files
}

#[tauri::command]
pub async fn ensure_waveform(folder: String, which: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || ensure_waveform_blocking(folder, which))
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn wav_is_empty(wav: &std::path::Path) -> bool {
    std::fs::metadata(wav)
        .map(|m| m.len() <= 44)
        .unwrap_or(true)
}

pub(crate) fn track_wav(paths: &ProjectPaths, which: &str) -> Result<PathBuf, String> {
    match which {
        "mic" => Ok(paths.mic()),
        "system" => Ok(paths.system()),
        _ => Err("which must be system|mic".into()),
    }
}

pub(crate) fn ensure_waveform_blocking(folder: String, which: String) -> Result<String, String> {
    let paths = ProjectPaths {
        folder: PathBuf::from(&folder),
    };
    let wav = track_wav(&paths, &which)?;
    if !wav.exists() || wav_is_empty(&wav) {
        return Ok(String::new());
    }
    let out = paths.folder.join(format!("wf_{which}.png"));
    crate::process::proc::generate_once(&out, || {
        let tmp = crate::process::proc::tmp_sibling(&out);
        let status = ffcmd_bg("ffmpeg")
            .args(["-v", "error", "-y", "-i"])
            .arg(&wav)
            .args([
                "-filter_complex",
                "dynaudnorm,showwavespic=s=1180x26:colors=#6b6b86:scale=sqrt",
                "-frames:v",
                "1",
            ])
            .arg(&tmp)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            let _ = std::fs::remove_file(&tmp);
            return Err("waveform render failed".into());
        }
        std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
        Ok(())
    })?;
    Ok(out.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn ensure_preview_audio(folder: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || ensure_preview_audio_blocking(folder))
        .await
        .map_err(|e| e.to_string())?
}

struct Track {
    wav: PathBuf,
    shift_ms: i64,
    volume: f32,
}

fn preview_tracks(paths: &ProjectPaths) -> Vec<Track> {
    let settings = crate::edit::seed::load_or_seed(paths).settings;
    let (mic_shift, sys_shift) = preview_audio_shifts(paths);
    [
        (paths.mic(), mic_shift, settings.audio_mic_volume),
        (paths.system(), sys_shift, settings.audio_sys_volume),
    ]
    .into_iter()
    .filter(|(wav, ..)| wav.exists())
    .map(|(wav, shift_ms, volume)| Track {
        wav,
        shift_ms,
        volume,
    })
    .collect()
}

const SOUND: &str = "preview_synced";

// INVARIANT: everything the mix bakes in is part of its name. The file is reused for as long as
// it exists, so a shift, a volume or a track left out of the name would go on playing after a change.
fn sound_name(tracks: &[Track]) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    for t in tracks {
        let file = std::fs::metadata(&t.wav).ok();
        let made = file.as_ref().and_then(|m| m.modified().ok());
        (t.wav.file_name(), t.shift_ms, t.volume.to_bits()).hash(&mut h);
        (file.map(|m| m.len()), made).hash(&mut h);
    }
    format!("{SOUND}_{:016x}.m4a", h.finish())
}

fn drop_old_sounds(folder: &std::path::Path, keep: &str) {
    for f in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        if name.starts_with(SOUND) && name != keep {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

pub(crate) fn ensure_preview_audio_blocking(folder: String) -> Result<String, String> {
    let paths = ProjectPaths {
        folder: PathBuf::from(&folder),
    };
    let mut tracks = preview_tracks(&paths);
    while !tracks.is_empty() {
        let name = sound_name(&tracks);
        let out = paths.folder.join(&name);
        crate::process::proc::generate_once(&out, || mix_sound(&tracks, &out))?;
        tracks = preview_tracks(&paths);
        if sound_name(&tracks) == name {
            drop_old_sounds(&paths.folder, &name);
            return Ok(out.to_string_lossy().to_string());
        }
    }
    Ok(String::new())
}

fn mix_sound(tracks: &[Track], out: &std::path::Path) -> Result<(), String> {
    let tmp = crate::process::proc::tmp_sibling(out);
    let mut cmd = ffcmd_bg("ffmpeg");
    cmd.args(["-v", "error", "-y"]);
    let (mut filter, mut mixed) = (String::new(), String::new());
    for (i, t) in tracks.iter().enumerate() {
        // INVARIANT: a late track is delayed by `adelay`, not by `-itsoffset`. `amix` lines its
        // inputs up by their first sample and throws an input's start time away.
        let late = t.shift_ms.max(0);
        crate::export::pipeline::audio_mux::add_offset(&mut cmd, t.shift_ms.min(0));
        cmd.arg("-i").arg(&t.wav);
        filter += &format!("[{i}:a]adelay={late}:all=1,volume={}[t{i}];", t.volume);
        mixed += &format!("[t{i}]");
    }
    filter += &format!("{mixed}amix=inputs={}:normalize=0[a]", tracks.len());
    let status = cmd
        .args(["-filter_complex", &filter, "-map", "[a]", "-c:a", "aac"])
        .arg(&tmp)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        let _ = std::fs::remove_file(&tmp);
        return Err("preview audio mux failed".into());
    }
    std::fs::rename(&tmp, out).map_err(|e| e.to_string())
}

pub(crate) fn preview_audio_shifts(paths: &ProjectPaths) -> (i64, i64) {
    let log = match crate::events::model::EventLog::load(&paths.events()) {
        Ok(l) => l,
        Err(_) => return (0, 0),
    };
    let tl = crate::export::pipeline::timeline::build_timeline(paths, &log, 60);
    let vs = tl.frames.first().copied().unwrap_or(0);
    let offset = crate::edit::seed::load_or_seed(paths)
        .settings
        .audio_offset_ms as i64;
    let shift = |t| crate::export::pipeline::audio_shift_ms(t, vs, 0);
    (shift(tl.mic_ms) + offset, shift(tl.system_ms))
}

#[cfg(test)]
#[path = "thumbs_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "thumbs_sound_tests.rs"]
mod sound_tests;
