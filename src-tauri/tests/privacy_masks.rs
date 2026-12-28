use std::process::Command;

use cursor_zoom_lib::edit::clip::Clip;
use cursor_zoom_lib::edit::model::{EffectKind, EffectRegion};
use cursor_zoom_lib::edit::seed::load_or_seed;
use cursor_zoom_lib::export::pipeline::exporter::export;
use cursor_zoom_lib::export::preview::{render_preview, PreviewAt};
use cursor_zoom_lib::export::settings::ExportSettings;
use cursor_zoom_lib::session::paths::ProjectPaths;

fn ffmpeg(args: &[&str]) -> bool {
    Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y"])
        .args(args)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

const STRIPES: &str = "if(lt(mod(X,4),2),16,235)";

fn take(name: &str, luma: &str) -> Option<ProjectPaths> {
    let dir = std::env::temp_dir().join(format!("tcursor_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let (video, cam) = (dir.join("video.mp4"), dir.join("webcam.webm"));
    let made = ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "color=c=black:s=640x360:r=30:d=3",
        "-vf",
        &format!("geq=lum='{luma}':cb=128:cr=128"),
        "-c:v",
        "libx264",
        "-qp",
        "0",
        "-pix_fmt",
        "yuv420p",
        video.to_str()?,
    ]) && ffmpeg(&[
        "-f",
        "lavfi",
        "-i",
        "color=c=red:s=160x120:r=30:d=3",
        "-c:v",
        "libvpx",
        "-b:v",
        "1M",
        cam.to_str()?,
    ]);
    if !made {
        eprintln!("privacy_masks: ffmpeg is not on PATH; skipping");
        return None;
    }
    let events =
        r#"{"started_unix_ms":0,"screen":{"w":640,"h":360,"origin_x":0,"origin_y":0},"events":[]}"#;
    std::fs::write(dir.join("events.json"), events).ok()?;
    Some(ProjectPaths { folder: dir })
}

fn with_effects(paths: &ProjectPaths, effects: Vec<EffectRegion>) {
    let mut doc = load_or_seed(paths);
    doc.effects = effects;
    doc.save(&paths.edit()).expect("save edit.json");
}

fn rgb_at(paths: &ProjectPaths, at: PreviewAt) -> (Vec<[u8; 3]>, usize) {
    let platform = cursor_zoom_lib::platform::current();
    decode(render_preview(paths, at, platform.system.as_ref()).expect("render a frame"))
}

fn exported_rgb_at(paths: &ProjectPaths, out_ms: u32) -> (Vec<[u8; 3]>, usize) {
    let platform = cursor_zoom_lib::platform::current();
    export(
        paths,
        ExportSettings::default(),
        platform.system.as_ref(),
        &Default::default(),
        |_| {},
    )
    .expect("export");
    let png = paths.folder.join(format!("frame_{out_ms}.png"));
    let at = format!("{}.{:03}", out_ms / 1000, out_ms % 1000);
    let final_mp4 = paths.folder.join("final.mp4");
    assert!(ffmpeg(&[
        "-ss",
        &at,
        "-i",
        final_mp4.to_str().unwrap(),
        "-frames:v",
        "1",
        png.to_str().unwrap()
    ]));
    decode(std::fs::read(png).expect("frame png"))
}

fn decode(png: Vec<u8>) -> (Vec<[u8; 3]>, usize) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .expect("png header");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("png frame");
    let step = info.color_type.samples();
    let px = buf[..info.buffer_size()]
        .chunks(step)
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    (px, info.width as usize)
}

fn blur_everything() -> EffectRegion {
    EffectRegion {
        id: "e1".into(),
        kind: EffectKind::Blur,
        start_ms: 0,
        end_ms: 2000,
        fade_in_ms: 250,
        fade_out_ms: 250,
        mode: None,
        dim: None,
        radius: None,
        feather: None,
        layer: 0,
        rect: Some([0.0, 0.0, 1.0, 1.0]),
        strength: None,
        roundness: None,
        object: None,
    }
}

fn centre_contrast(px: &[[u8; 3]], w: usize) -> i32 {
    let row = px.len() / w / 2;
    let span = &px[row * w + w / 2 - 24..row * w + w / 2 + 24];
    let lum = |p: &[u8; 3]| p[1] as i32;
    span.iter().map(lum).max().unwrap() - span.iter().map(lum).min().unwrap()
}

#[test]
fn a_privacy_blur_flattens_the_recording_and_leaves_the_webcam_alone() {
    let Some(paths) = take("privacy_blur", STRIPES) else {
        return;
    };
    with_effects(&paths, Vec::new());
    let (plain, w) = rgb_at(&paths, PreviewAt::Clip(1000));
    with_effects(&paths, vec![blur_everything()]);
    let (masked, _) = rgb_at(&paths, PreviewAt::Clip(1000));

    assert!(
        centre_contrast(&plain, w) > 150,
        "the unmasked stripes are sharp: {}",
        centre_contrast(&plain, w)
    );
    assert!(
        centre_contrast(&masked, w) < 12,
        "a blur over the whole recording leaves no stripe: {}",
        centre_contrast(&masked, w)
    );
    let red = |i: usize| {
        plain
            .get(i)
            .is_some_and(|p| p[0] > 200 && p[1] < 60 && p[2] < 60)
    };
    let inner = |i: usize| {
        let (x, y) = ((i % w) as i64, (i / w) as i64);
        (-2..=2).all(|dy| (-2..=2).all(|dx| red(((y + dy) * w as i64 + x + dx) as usize)))
    };
    let bubble: Vec<usize> = (0..plain.len()).filter(|&i| inner(i)).collect();
    assert!(
        bubble.len() > 400,
        "the webcam bubble is in the frame: {} px",
        bubble.len()
    );
    let touched = bubble.iter().filter(|&&i| masked[i] != plain[i]).count();
    assert_eq!(touched, 0, "{touched} webcam pixels changed under the mask");
}

#[test]
fn a_clip_dissolve_keeps_the_latched_frame_masked_after_the_region_ends() {
    let Some(paths) = take("privacy_dissolve", &format!("if(lt(T,1.5),{STRIPES},128)")) else {
        return;
    };
    let mut doc = load_or_seed(&paths);
    let end = doc.clip_ms;
    doc.clips = vec![
        Clip {
            id: "cl1".into(),
            src_in_ms: 0,
            src_out_ms: 1000,
            transition_in_ms: 0,
        },
        Clip {
            id: "cl2".into(),
            src_in_ms: 1500,
            src_out_ms: end,
            transition_in_ms: 400,
        },
    ];
    doc.save(&paths.edit()).expect("save edit.json");
    for (path, open) in [
        ("preview", rgb_at(&paths, PreviewAt::Out(1200))),
        ("export", exported_rgb_at(&paths, 1200)),
    ] {
        assert!(
            centre_contrast(&open.0, open.1) > 40,
            "{path}: at 1200 ms the dissolve still shows the first clip's striped last frame: {}",
            centre_contrast(&open.0, open.1)
        );
    }
    let mut blur = blur_everything();
    (blur.end_ms, blur.fade_in_ms, blur.fade_out_ms) = (1000, 0, 100);
    with_effects(&paths, vec![blur]);
    for (path, masked) in [
        ("preview", rgb_at(&paths, PreviewAt::Out(1200))),
        ("export", exported_rgb_at(&paths, 1200)),
    ] {
        assert!(
            centre_contrast(&masked.0, masked.1) < 12,
            "{path}: the latched frame is from inside the blurred range, so it stays blurred: {}",
            centre_contrast(&masked.0, masked.1)
        );
    }
}
