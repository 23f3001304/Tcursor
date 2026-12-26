use super::*;

fn part(path: &str, first_ms: Option<u64>) -> Part {
    Part {
        path: PathBuf::from(path),
        first_ms,
    }
}

#[test]
fn part_paths_are_numbered_siblings_of_the_output() {
    let out = PathBuf::from("C:/rec/video.mp4");
    assert_eq!(part_path(&out, 1), PathBuf::from("C:/rec/video.part1.mp4"));
    assert_eq!(
        part_path(&out, 12),
        PathBuf::from("C:/rec/video.part12.mp4")
    );
}

#[test]
fn concat_list_uses_forward_slashes_and_escapes_quotes_by_reopening() {
    let parts = vec![
        part(r"C:\O'Brien\video.mp4", Some(0)),
        part(r"C:\O'Brien\video.part1.mp4", Some(0)),
    ];
    let list = concat_list(&parts);
    assert!(list.contains("file 'C:/O'\\''Brien/video.mp4'\n"), "{list}");
    assert!(
        list.contains("file 'C:/O'\\''Brien/video.part1.mp4'\n"),
        "{list}"
    );
    assert!(
        !list.contains("\\'B"),
        "backslash-escaped quote is not parsable by av_get_token: {list}"
    );
}

#[test]
fn concat_list_is_one_line_per_part_in_order() {
    let parts: Vec<Part> = (0..3)
        .map(|i| part(&format!("/r/v{i}.mp4"), None))
        .collect();
    assert_eq!(
        concat_list(&parts),
        "file '/r/v0.mp4'\nfile '/r/v1.mp4'\nfile '/r/v2.mp4'\n"
    );
}

#[test]
fn concat_list_carries_the_sync_clock_span_as_each_part_duration() {
    let parts = vec![
        part("/r/video.mp4", Some(25)),
        part("/r/video.part1.mp4", Some(1555)),
        part("/r/video.part2.mp4", Some(3555)),
    ];
    assert_eq!(
        concat_list(&parts),
        "file '/r/video.mp4'\nduration 1.530\n\
         file '/r/video.part1.mp4'\nduration 2.000\n\
         file '/r/video.part2.mp4'\n"
    );
}

#[test]
fn duration_directives_render_millisecond_precision() {
    let parts = vec![
        part("/r/a.mp4", Some(0)),
        part("/r/b.mp4", Some(7)),
        part("/r/c.mp4", Some(61_009)),
    ];
    let list = concat_list(&parts);
    assert!(list.contains("duration 0.007\n"), "{list}");
    assert!(list.contains("duration 61.002\n"), "{list}");
}

#[test]
fn a_part_without_frames_emits_no_duration_directive() {
    let parts = vec![
        part("/r/a.mp4", Some(100)),
        part("/r/b.mp4", None),
        part("/r/c.mp4", Some(900)),
    ];
    let list = concat_list(&parts);
    assert_eq!(list.matches("duration ").count(), 0, "{list}");
}

fn shot(width: u32, height: u32, ms: u64) -> Frame {
    Frame {
        width,
        height,
        bgra: [0, 0, 255, 255].repeat((width * height) as usize),
        ts: crate::domain::time::Timestamp(ms),
    }
}

fn probe(video: &Path, what: &str) -> String {
    let out = ffcmd("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0", "-count_packets"])
        .args(["-show_entries", what, "-of", "csv=p=0"])
        .arg(video)
        .output()
        .expect("ffprobe");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn take(name: &str, w: u32, h: u32) -> (PathBuf, Box<VfrSegments>) {
    let out = std::env::temp_dir().join(format!("tcursor-vfr-{name}.mp4"));
    let _ = std::fs::remove_file(&out);
    let sink = VfrSegments::new(&out.to_string_lossy(), w, h).expect("ffmpeg");
    (out, Box::new(sink))
}

#[test]
fn a_window_smaller_than_its_estimated_size_is_still_recorded() {
    let (out, mut sink) = take("estimate", 654, 367);
    for ms in [0, 17, 34] {
        assert!(sink.push(&shot(641, 361, ms)).unwrap(), "frame dropped");
    }
    sink.finish().unwrap();
    assert_eq!(
        probe(&out, "stream=width,height,nb_read_packets"),
        "640,360,3"
    );
}

#[test]
fn a_window_resized_during_the_take_keeps_recording() {
    let (out, mut sink) = take("resize", 640, 360);
    for (w, h) in [(640, 360), (600, 400), (700, 300)] {
        assert!(sink.push(&shot(w, h, w as u64)).unwrap(), "{w}x{h} dropped");
    }
    sink.finish().unwrap();
    assert_eq!(
        probe(&out, "stream=width,height,nb_read_packets"),
        "640,360,3"
    );
}

#[test]
fn a_placed_frame_keeps_every_pixel_where_it_was() {
    let mut f = shot(4, 2, 0);
    f.bgra[16..20].copy_from_slice(&[9, 9, 9, 9]);
    let p = placed(&f, 2, 4);
    assert_eq!((p.width, p.height, p.bgra.len()), (2, 4, 32));
    assert_eq!(p.bgra[8..12], [9, 9, 9, 9]);
    assert!(p.bgra[16..].iter().all(|&b| b == 0));
}

#[test]
fn the_joined_recording_is_bt709_and_says_so() {
    let (out, mut sink) = take("colour", 640, 360);
    sink.push(&shot(640, 360, 0)).unwrap();
    sink.split().unwrap();
    sink.push(&shot(640, 360, 100)).unwrap();
    sink.finish().unwrap();
    assert_eq!(
        probe(
            &out,
            "stream=color_range,color_space,color_transfer,color_primaries"
        ),
        "tv,bt709,bt709,bt709"
    );
    let raw = ffcmd("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&out)
        .args([
            "-frames:v",
            "1",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "yuv420p",
            "-",
        ])
        .output()
        .expect("ffmpeg")
        .stdout;
    let luma = raw[640 * 180 + 320];
    assert!(luma.abs_diff(63) <= 3, "red has luma {luma}, BT.709 is 63");
}

#[test]
fn a_recorder_that_lost_its_encoder_says_so() {
    let (_, mut sink) = take("lost", 64, 64);
    drop(sink.sink.take());
    assert!(sink.push(&shot(64, 64, 0)).is_err());
}
