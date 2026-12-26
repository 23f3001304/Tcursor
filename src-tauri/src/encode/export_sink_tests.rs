use super::*;

fn out(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("tcursor-sink-{}-{name}", std::process::id()))
}

fn gray(w: u32, h: u32) -> Vec<u8> {
    vec![128u8; Pixels::Nv12.bytes(w, h)]
}

#[test]
fn an_export_says_which_colours_it_holds() {
    let path = out("tags.mp4");
    let to = path.to_str().expect("utf8");
    let settings = ExportSettings::default();
    let mut sink = ExportSink::new(to, (320, 180), 30, &settings, Pixels::Nv12).expect("ffmpeg");
    for _ in 0..8 {
        sink.push(&gray(320, 180)).expect("written");
    }
    sink.finish().expect("encoded");
    let said = ffcmd("ffprobe")
        .args(["-v", "error", "-show_entries"])
        .arg("stream=color_space,color_transfer,color_primaries,color_range,nb_frames")
        .args(["-of", "csv=p=0"])
        .arg(&path)
        .output()
        .expect("ffprobe");
    let said = String::from_utf8_lossy(&said.stdout).trim().to_string();
    let _ = std::fs::remove_file(&path);
    assert_eq!(said, "tv,bt709,bt709,bt709,8");
}

#[test]
fn a_failed_encoder_says_why() {
    let path = out("no-such-folder").join("x.mp4");
    let settings = ExportSettings::default();
    let to = path.to_str().expect("utf8");
    let mut sink = ExportSink::new(to, (320, 180), 30, &settings, Pixels::Nv12).expect("spawned");
    let mut failed = None;
    for _ in 0..200 {
        if let Err(e) = sink.push(&gray(320, 180)) {
            failed = Some(e);
            break;
        }
    }
    let e = match failed {
        Some(e) => e,
        None => sink.finish().expect_err("nowhere to write"),
    };
    assert!(e.to_string().contains("No such file"), "{e}");
}
