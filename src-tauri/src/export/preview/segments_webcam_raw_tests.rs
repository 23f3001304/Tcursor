use super::*;
use crate::session::sync::Segment;

struct Take(ProjectPaths);

impl Take {
    fn new(name: &str) -> Self {
        let id = std::process::id();
        let folder = std::env::temp_dir().join(format!("tcursor_wcraw_{name}_{id}"));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        Self(ProjectPaths { folder })
    }

    // Written to a pipe, so the file stores no length: the way a browser hands over a webcam.
    fn film(&self, file: &str, secs: f32) {
        let out = crate::process::proc::ffcmd("ffmpeg")
            .args(["-v", "error", "-f", "lavfi", "-i"])
            .arg(format!("testsrc=size=160x120:rate=30:duration={secs}"))
            .args(["-c:v", "libvpx-vp9", "-deadline", "realtime"])
            .args(["-cpu-used", "8", "-f", "webm", "-"])
            .output()
            .unwrap();
        let path = self.0.folder.join(file);
        std::fs::write(&path, out.stdout).unwrap();
        let stored = crate::export::pipeline::ffio::probe_duration(&path).unwrap();
        assert_eq!(stored, 0.0, "the test needs a file without a length");
    }

    fn join(&self, starts: &[(&str, u64)]) -> u64 {
        let segment = |(path, start_ms): &(&str, u64)| Segment {
            path: path.to_string(),
            start_ms: *start_ms,
        };
        let sync = SyncLog {
            webcam_segments: starts.iter().map(segment).collect(),
            ..Default::default()
        };
        merge_webcam_segments(&self.0, &sync).unwrap();
        length_ms(&self.0.webcam())
    }

    fn pictures(&self) -> Vec<f64> {
        let out = crate::process::proc::ffcmd("ffprobe")
            .args(["-v", "error", "-show_entries", "packet=pts_time"])
            .args(["-of", "csv=p=0"])
            .arg(self.0.webcam())
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        let time = |l: &str| l.trim_end_matches(',').parse().ok();
        text.lines().filter_map(time).collect()
    }
}

impl Drop for Take {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0.folder);
    }
}

#[test]
fn a_switched_camera_starts_when_it_was_switched_to() {
    let take = Take::new("switch");
    take.film("webcam.webm", 1.0);
    take.film("webcam_2.webm", 0.5);
    let ms = take.join(&[("webcam_2.webm", 1200)]);
    assert!(ms.abs_diff(1700) < 80, "1.2 s, then 0.5 s: {ms}");
}

#[test]
fn a_take_joined_with_wrong_lengths_is_joined_again_from_its_parts() {
    let take = Take::new("again");
    std::fs::create_dir_all(take.0.folder.join(KEPT)).unwrap();
    take.film("segments/webcam.webm", 1.0);
    take.film("segments/webcam_2.webm", 0.5);
    take.film("webcam.webm", 3.2);
    let ms = take.join(&[("webcam_2.webm", 1200)]);
    assert!(ms.abs_diff(1700) < 80, "{ms}");
    let made = |t: &Take| std::fs::metadata(t.0.webcam()).unwrap().modified().unwrap();
    let before = made(&take);
    take.join(&[("webcam_2.webm", 1200)]);
    assert_eq!(made(&take), before, "a right one is left alone");
}

#[test]
fn a_camera_that_started_late_keeps_its_pictures_on_time() {
    let take = Take::new("late");
    take.film("webcam.webm", 1.0);
    let ms = take.join(&[("webcam.webm", 250)]);
    let at = take.pictures();
    assert_eq!(
        at[0], 0.0,
        "the first picture stands until the camera is live"
    );
    assert!((at[1] - 0.283).abs() < 0.005, "{at:?}");
    assert!(ms.abs_diff(1250) < 50, "{ms}");
    assert_eq!(take.join(&[("webcam.webm", 250)]), ms, "it moves only once");
}

#[test]
fn a_late_first_camera_and_a_switch_add_up() {
    let take = Take::new("both");
    take.film("webcam.webm", 0.5);
    take.film("webcam_2.webm", 0.5);
    let ms = take.join(&[("webcam.webm", 300), ("webcam_2.webm", 1000)]);
    assert!(ms.abs_diff(1500) < 80, "{ms}");
}
