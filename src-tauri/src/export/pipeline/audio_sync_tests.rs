use super::tests::mux;
use super::*;

const RATE: usize = 48_000;

pub fn click_wav(path: &Path, len_s: f64, at_s: f64) {
    let n = (len_s * RATE as f64) as usize;
    let at = (at_s * RATE as f64) as usize;
    let data: Vec<u8> = (0..n)
        .flat_map(|i| {
            (if i >= at && i < at + 480 {
                20_000i16
            } else {
                0
            })
            .to_le_bytes()
        })
        .collect();
    let mut w: Vec<u8> = Vec::new();
    w.extend(b"RIFF");
    w.extend((36 + data.len() as u32).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend((RATE as u32).to_le_bytes());
    w.extend((RATE as u32 * 2).to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend((data.len() as u32).to_le_bytes());
    w.extend(data);
    std::fs::write(path, w).unwrap();
}

pub fn clicks(file: &Path) -> Vec<f64> {
    let out = crate::process::proc::ffcmd("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(file)
        .args(["-af", "aresample=async=1:first_pts=0"])
        .args(["-ac", "1", "-ar", "48000", "-f", "s16le", "-"])
        .output()
        .unwrap()
        .stdout;
    let s: Vec<i32> = out
        .chunks_exact(2)
        .map(|b| i32::from(i16::from_le_bytes([b[0], b[1]])).abs())
        .collect();
    let (mut found, mut i) = (Vec::new(), 0);
    while i < s.len() {
        if s[i] > 4000 {
            found.push(i as f64 / RATE as f64);
            i += RATE / 10;
        } else {
            i += 1;
        }
    }
    found
}

pub struct Take {
    pub paths: ProjectPaths,
    pub tmp: PathBuf,
}

pub fn take(name: &str, secs: &str) -> Take {
    let folder = std::env::temp_dir().join(format!("tcursor-sync-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let tmp = folder.join("tmp_export.mp4");
    let src = format!("color=c=black:s=64x64:d={secs}:r=30");
    let made = crate::process::proc::ffcmd("ffmpeg")
        .args(["-y", "-v", "error", "-f", "lavfi", "-i", &src])
        .args(["-c:v", "libx264", "-pix_fmt", "yuv420p"])
        .arg(&tmp)
        .status()
        .expect("these tests need ffmpeg on PATH");
    assert!(made.success());
    Take {
        paths: ProjectPaths { folder },
        tmp,
    }
}

impl Take {
    fn mux(&self, mic: i64, sys: i64, dur_ms: u64, segs: &[AudioSeg]) -> Vec<f64> {
        let mp4 = Format::Mp4;
        mux(
            &self.tmp,
            &self.paths,
            mp4,
            mic,
            sys,
            1.0,
            1.0,
            dur_ms,
            segs,
        )
        .expect("mux");
        let got = clicks(&self.paths.folder.join("final.mp4"));
        let _ = std::fs::remove_dir_all(&self.paths.folder);
        got
    }
}

pub fn seg(start_s: f64, end_s: f64, factor: f64) -> AudioSeg {
    AudioSeg {
        start_s,
        end_s,
        factor,
        silent: false,
    }
}

pub fn near(got: &[f64], want: &[f64]) {
    let ok = got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.03);
    assert!(ok, "clicks at {got:?}, wanted {want:?}");
}

#[test]
fn a_mic_that_started_late_does_not_drag_the_system_sound_with_it() {
    let t = take("mix", "3");
    click_wav(&t.paths.mic(), 2.0, 1.0);
    click_wav(&t.paths.system(), 2.0, 1.0);
    near(&t.mux(500, -250, 3000, &[]), &[0.75, 1.5]);
}

#[test]
fn a_mic_that_started_late_stays_in_place_through_a_cut() {
    let t = take("cut", "2");
    click_wav(&t.paths.mic(), 2.0, 1.0);
    let segs = [seg(0.0, 1.0, 1.0), seg(1.0, 2.0, 1.0)];
    near(&t.mux(500, 0, 2000, &segs), &[1.5]);
}

#[test]
fn sound_that_ends_before_the_picture_does_not_pull_the_next_clip_forward() {
    let t = take("short", "2.5");
    click_wav(&t.paths.mic(), 2.0, 0.2);
    let segs = [seg(1.5, 3.0, 1.0), seg(0.0, 1.0, 1.0)];
    near(&t.mux(0, 0, 2500, &segs), &[1.7]);
}

#[test]
fn slow_motion_does_not_pull_the_sound_after_it_forward() {
    let t = take("slow", "5");
    click_wav(&t.paths.mic(), 5.0, 4.0);
    let slow = seg(0.0, 0.25, 0.25);
    let segs = [
        slow.clone(),
        slow.clone(),
        slow.clone(),
        slow,
        seg(3.9, 4.5, 1.0),
    ];
    near(&t.mux(0, 0, 4600, &segs), &[4.1]);
}

#[test]
fn a_failed_mux_keeps_the_last_good_export_and_says_what_went_wrong() {
    let t = take("fail", "1");
    let made = crate::process::proc::ffcmd("ffmpeg")
        .args(["-y", "-v", "error", "-f", "lavfi", "-i"])
        .arg("color=c=black:s=64x64:d=1:r=30")
        .args(["-c:v", "libvpx", "-f", "webm"])
        .arg(&t.tmp)
        .status()
        .unwrap();
    assert!(made.success());
    click_wav(&t.paths.mic(), 1.0, 0.5);
    let last = t.paths.folder.join("final.mp4");
    std::fs::write(&last, b"the last good export").unwrap();
    let e = mux(&t.tmp, &t.paths, Format::Mp4, 0, 0, 1.0, 1.0, 1000, &[]).unwrap_err();
    assert_eq!(std::fs::read(&last).unwrap(), b"the last good export");
    let left = std::fs::read_dir(&t.paths.folder).unwrap().count();
    assert_eq!(
        left, 3,
        "only the video, the mic and the last export remain"
    );
    assert!(format!("{e:#}").contains("codec"), "no reason given: {e:#}");
    let _ = std::fs::remove_dir_all(&t.paths.folder);
}
