use super::encoder::Encoder;
use super::frames::EncoderSpec;
use super::output::HEVC;
use super::rig::{first_row, pixels, Rig, BLUE, RED};
use super::watch::SendWatch;
use crate::export::pipeline::ffio::{probe_dims, probe_duration};
use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::time::Duration;
use wgc_windows::core::Interface;
use wgc_windows::Win32::Graphics::Direct3D11::ID3D11Multithread;
use windows_capture::capture::GraphicsCaptureApiHandler;

const DIMS: (u32, u32) = (640, 360);

#[test]
fn a_still_screen_is_recorded_up_to_the_stop() {
    let Some(mut rig) = Rig::new("still-tail") else {
        return;
    };
    rig.show(0, DIMS, RED).unwrap();
    rig.show(17, DIMS, RED).unwrap();
    rig.at_ms(3000);
    let path = rig.path.clone();
    let done = rig.recorder().stop();
    assert_eq!(done.error, None);
    assert_eq!(done.frame_ts, vec![0, 17, 3000]);
    let secs = probe_duration(&path).unwrap();
    assert!(secs >= 2.98, "video.mp4 is only {secs} s long");
}

#[test]
fn a_still_window_that_closes_keeps_its_last_seconds() {
    let Some(mut rig) = Rig::new("closed-tail") else {
        return;
    };
    rig.show(0, DIMS, RED).unwrap();
    rig.at_ms(2000);
    rig.cap.on_closed().unwrap();
    assert_eq!(*rig.frame_ts.lock().unwrap(), vec![0, 2000]);
}

#[test]
fn nothing_shown_during_a_pause_reaches_the_file() {
    let Some(mut rig) = Rig::new("paused-tail") else {
        return;
    };
    rig.show(0, DIMS, RED).unwrap();
    rig.totals.pause(1000);
    rig.paused.store(true, Ordering::SeqCst);
    rig.show(1500, DIMS, BLUE).unwrap();
    rig.at_ms(5000);
    let path = rig.path.clone();
    let done = rig.recorder().stop();
    assert_eq!(done.frame_ts, vec![0, 1000]);
    for [r, _, b] in pixels(&path) {
        assert!(r > 200 && b < 60, "a paused frame was recorded");
    }
}

#[test]
fn a_late_frame_cannot_reopen_a_finished_file() {
    let Some(mut rig) = Rig::new("late-frame") else {
        return;
    };
    rig.show(0, DIMS, RED).unwrap();
    rig.show(17, DIMS, RED).unwrap();
    rig.cap.on_closed().unwrap();
    let saved = std::fs::metadata(&rig.path).unwrap().len();
    let _ = rig.show(34, DIMS, BLUE);
    assert!(rig.cap.encoder.is_none(), "a second encoder was opened");
    assert_eq!(std::fs::metadata(&rig.path).unwrap().len(), saved);
}

#[test]
fn an_odd_sized_window_is_recorded_pixel_for_pixel() {
    let Some(mut rig) = Rig::new("odd-size") else {
        return;
    };
    let (w, h) = (641u32, 361u32);
    let mut striped = Vec::with_capacity((w * h * 4) as usize);
    for i in 0..w * h {
        let v = if (i % w / 2) % 2 == 0 { 255 } else { 0 };
        striped.extend([v, v, v, 255]);
    }
    rig.show_pixels(0, (w, h), &striped).unwrap();
    rig.at_ms(500);
    let path = rig.path.clone();
    assert_eq!(rig.recorder().stop().error, None);
    assert_eq!(probe_dims(&path).unwrap(), (640, 360));
    let row = first_row(&path, 180);
    let contrast = |x: usize| (i32::from(row[x * 3]) - i32::from(row[(x + 2) * 3])).abs();
    let worst = (4..630).step_by(2).map(contrast).min().unwrap();
    assert!(worst > 150, "the stripes blurred together ({worst})");
}

#[test]
fn a_window_resized_during_the_take_tells_its_new_size_once_it_rests() {
    let Some(mut rig) = Rig::new("resized") else {
        return;
    };
    rig.show(0, DIMS, RED).unwrap();
    for i in 1..=4u32 {
        let grown = (DIMS.0 + i * 40, DIMS.1);
        rig.show(u64::from(i) * 100, grown, RED).unwrap();
    }
    assert_eq!(*rig.sizes.lock().unwrap(), [(0, 640, 360)]);
    rig.at_ms(1000);
    assert!(rig.cap.beat());
    assert_eq!(*rig.sizes.lock().unwrap(), [(0, 640, 360), (400, 800, 360)]);
}

#[test]
fn an_encoder_that_cannot_open_ends_the_take() {
    let missing = std::env::temp_dir().join("tcursor-no-such-dir/video.mp4");
    let Some(mut rig) = Rig::at(missing) else {
        return;
    };
    assert!(rig.show(0, DIMS, RED).is_err());
    assert_eq!(rig.ended.lock().unwrap().len(), 1, "nobody was told");
}

#[test]
fn a_file_that_can_no_longer_be_written_cannot_hang_the_stop() {
    let path = std::env::temp_dir().join("tcursor-cap-unwritable.mp4");
    let Some(rig) = Rig::watched(path, SendWatch::hasty()) else {
        return;
    };
    let (path, ended) = (rig.path.clone(), rig.ended.clone());
    let recorder = rig.streaming((1280, 720));
    std::thread::sleep(Duration::from_millis(1500));
    let file = std::fs::File::open(&path).unwrap();
    file.lock().unwrap();
    std::thread::sleep(Duration::from_secs(6));
    let (tx, rx) = channel();
    std::thread::spawn(move || tx.send(recorder.stop().error));
    let error = rx.recv_timeout(Duration::from_secs(20));
    assert!(error.expect("stop never came back").is_some());
    assert_eq!(ended.lock().unwrap().len(), 1, "told once");
}

#[test]
fn a_still_screen_keeps_beating_so_the_stop_stays_quick() {
    let Some(mut rig) = Rig::new("beat") else {
        return;
    };
    rig.show(0, DIMS, RED).unwrap();
    for ms in (100..=2000).step_by(100) {
        rig.at_ms(ms);
        assert!(rig.cap.beat());
    }
    assert_eq!(*rig.frame_ts.lock().unwrap(), [0, 500, 1000, 1500, 2000]);
    rig.paused.store(true, Ordering::SeqCst);
    rig.at_ms(9000);
    assert!(rig.cap.beat());
    assert_eq!(rig.frame_ts.lock().unwrap().len(), 5, "beat during a pause");
    rig.cap.on_closed().unwrap();
    assert!(!rig.cap.beat(), "beating after the file was closed");
}

#[test]
fn a_display_wider_than_h264_allows_is_still_recorded() {
    let Some(mut rig) = Rig::new("ultrawide") else {
        return;
    };
    let probe = std::env::temp_dir().join("tcursor-cap-hevc-probe.mp4");
    let spec = EncoderSpec {
        fps: 60,
        path: probe.to_string_lossy().into_owned(),
    };
    if Encoder::start(HEVC, &spec, (640, 360)).is_err() {
        eprintln!("no HEVC encoder here, skipping");
        return;
    }
    rig.show(0, (5120, 1440), RED).unwrap();
    rig.at_ms(500);
    let path = rig.path.clone();
    let done = rig.recorder().stop();
    assert_eq!((done.error, done.frames), (None, 2));
    assert_eq!(probe_dims(&path).unwrap(), (5120, 1440));
}

#[test]
fn the_capture_and_the_encoder_may_use_the_graphics_device_at_once() {
    let Some(rig) = Rig::new("shared-device") else {
        return;
    };
    let device: ID3D11Multithread = rig.cap.gfx.device.cast().unwrap();
    assert!(unsafe { device.GetMultithreadProtected() }.as_bool());
}
