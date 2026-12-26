use super::*;
use crate::domain::time::Timestamp;

fn frame(width: u32, height: u32) -> Frame {
    Frame {
        width,
        height,
        bgra: vec![1, 2, 3, 4],
        ts: Timestamp(0),
    }
}

#[test]
fn writes_matching_frame_and_does_not_warn() {
    let mut buf: Vec<u8> = Vec::new();
    let mut warned = false;
    let written = write_or_skip(&mut buf, &frame(2, 2), (2, 2), &mut warned).unwrap();
    assert!(written);
    assert_eq!(buf, vec![1, 2, 3, 4]);
    assert!(!warned);
}

#[test]
fn skips_mismatched_frame_with_ok_false_and_no_write() {
    let mut buf: Vec<u8> = Vec::new();
    let mut warned = false;
    let result = write_or_skip(&mut buf, &frame(3, 3), (2, 2), &mut warned);
    assert_eq!(result.unwrap(), false);
    assert!(buf.is_empty());
    assert!(warned);
}

#[test]
fn warned_flag_latches_so_repeated_mismatches_only_flag_once() {
    let mut buf: Vec<u8> = Vec::new();
    let mut warned = false;
    assert!(!write_or_skip(&mut buf, &frame(3, 3), (2, 2), &mut warned).unwrap());
    assert!(warned);
    assert!(!write_or_skip(&mut buf, &frame(3, 3), (2, 2), &mut warned).unwrap());
    assert!(buf.is_empty());
    assert!(warned);
}

#[test]
fn recovers_and_writes_once_dimensions_match_again() {
    let mut buf: Vec<u8> = Vec::new();
    let mut warned = false;
    assert!(!write_or_skip(&mut buf, &frame(3, 3), (2, 2), &mut warned).unwrap());
    assert!(write_or_skip(&mut buf, &frame(2, 2), (2, 2), &mut warned).unwrap());
    assert_eq!(buf, vec![1, 2, 3, 4]);
}

#[test]
fn every_recording_is_converted_and_tagged_as_bt709() {
    for vfr in [true, false] {
        let args = capture_args("h264_nvenc", (1920, 1080), 60.0, vfr);
        let input = args.iter().position(|a| a == "-i").unwrap();
        let after = |flag: &str| {
            let at = args.iter().position(|a| a == flag).expect(flag);
            assert!(at > input, "{flag} describes the input, not the file");
            args[at + 1].as_str()
        };
        assert!(after("-vf").starts_with("scale=out_color_matrix=bt709:out_range=tv"));
        for tag in ["-colorspace", "-color_primaries", "-color_trc"] {
            assert_eq!(after(tag), "bt709");
        }
        assert_eq!(after("-color_range"), "tv");
    }
}

#[test]
fn a_live_recording_is_stamped_by_the_clock_and_never_resampled() {
    let live = capture_args("libx264", (640, 360), 0.0, true).join(" ");
    assert!(live.contains("-use_wallclock_as_timestamps 1 -i pipe:0"));
    assert!(live.contains("-fps_mode passthrough"));
    assert!(live.ends_with("-movflags +hybrid_fragmented -frag_duration 1000000"));
    let paced = capture_args("libx264", (640, 360), 30.0, false).join(" ");
    assert!(paced.contains("-framerate 30.0000 -i pipe:0"));
    assert!(!paced.contains("passthrough"));
}
