use super::{classify_end, decode_args, hardware};
use std::path::Path;

#[test]
fn a_clean_exit_is_end_of_stream() {
    assert_eq!(classify_end(true, "exit code: 0", 1200, "").unwrap(), false);
}

#[test]
fn a_failed_exit_errors_with_the_stderr_tail() {
    let e = classify_end(false, "exit code: 1", 0, "moov atom not found")
        .unwrap_err()
        .to_string();
    assert!(
        e.contains("moov atom not found"),
        "stderr tail must survive into the message: {e}"
    );
    assert!(
        e.contains("0 frame(s)"),
        "frame count locates the failure: {e}"
    );
}

#[test]
fn a_failed_exit_without_stderr_is_still_an_error() {
    let e = classify_end(false, "exit code: 69", 42, "")
        .unwrap_err()
        .to_string();
    assert!(
        e.contains("no stderr output") && e.contains("42 frame(s)"),
        "{e}"
    );
}

#[test]
fn positive_output_rate_emits_r_after_i() {
    let args = decode_args(
        Path::new("v.mp4"),
        30.0,
        false,
        None,
        None,
        None,
        None,
        "nv12",
    );
    let i = args.iter().position(|a| a == "-i").unwrap();
    let r = args.iter().position(|a| a == "-r").unwrap();
    assert!(r > i, "-r must come after -i for an output rate: {args:?}");
    assert_eq!(args[r + 1], "30.0000");
}

#[test]
fn positive_input_rate_emits_r_before_i() {
    let args = decode_args(
        Path::new("v.mp4"),
        60.0,
        true,
        None,
        None,
        None,
        None,
        "bgra",
    );
    let i = args.iter().position(|a| a == "-i").unwrap();
    let r = args.iter().position(|a| a == "-r").unwrap();
    assert!(r < i, "-r must come before -i for an input rate: {args:?}");
}

#[test]
fn non_positive_rate_omits_r_entirely() {
    let args = decode_args(
        Path::new("v.mp4"),
        0.0,
        false,
        None,
        None,
        None,
        None,
        "nv12",
    );
    assert!(!args.iter().any(|a| a == "-r"), "unexpected -r in {args:?}");
}

#[test]
fn cover_scale_emits_the_boxs_own_w_h() {
    let args = decode_args(
        Path::new("w.mp4"),
        60.0,
        false,
        None,
        None,
        Some((448, 252)),
        None,
        "bgra",
    );
    let vf = args.iter().position(|a| a == "-vf").expect("no -vf");
    assert_eq!(
        args[vf + 1],
        "scale=448:252:force_original_aspect_ratio=increase,crop=448:252"
    );
}

#[test]
fn cover_scale_of_equal_dims_is_the_old_square_filter() {
    let args = decode_args(
        Path::new("w.mp4"),
        60.0,
        false,
        None,
        None,
        Some((420, 420)),
        None,
        "bgra",
    );
    let vf = args.iter().position(|a| a == "-vf").expect("no -vf");
    assert_eq!(
        args[vf + 1],
        "scale=420:420:force_original_aspect_ratio=increase,crop=420:420"
    );
}

#[test]
fn crop_is_exact_and_comes_before_any_scale() {
    let args = decode_args(
        Path::new("v.mp4"),
        60.0,
        false,
        None,
        Some((1696, 954)),
        None,
        None,
        "nv12",
    );
    let vf = args.iter().position(|a| a == "-vf").expect("no -vf");
    assert_eq!(args[vf + 1], "crop=1696:954:0:0");
    let both = decode_args(
        Path::new("w.mp4"),
        60.0,
        false,
        None,
        Some((1696, 954)),
        None,
        Some((848, 477)),
        "nv12",
    );
    let vf = both.iter().position(|a| a == "-vf").unwrap();
    assert_eq!(
        both[vf + 1],
        "crop=1696:954:0:0,scale=848:477:flags=fast_bilinear"
    );
    let none = decode_args(
        Path::new("v.mp4"),
        60.0,
        false,
        None,
        None,
        None,
        None,
        "nv12",
    );
    assert!(
        !none.iter().any(|a| a == "-vf"),
        "no filter without crop or scale: {none:?}"
    );
}

// A film with a bar near its right side, made half as large.
#[test]
fn a_picture_that_is_measured_has_everything_in_its_place() {
    let film = std::env::temp_dir().join(format!("tcursor-place-{}.mp4", std::process::id()));
    let (w, h) = (640usize, 64usize);
    let one = |i: usize| [if i % w >= 600 { 20u8 } else { 230 }; 3];
    let px: Vec<u8> = (0..w * h).flat_map(one).collect();
    let made = crate::process::proc::ffcmd("ffmpeg")
        .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24"])
        .args(["-s", "640x64", "-r", "30", "-i", "-"])
        .args(["-c:v", "libx264", "-qp", "4", "-pix_fmt", "yuv420p"])
        .arg(&film)
        .stdin(std::process::Stdio::piped())
        .spawn();
    let Ok(mut to) = made else {
        eprintln!("SKIPPED: no ffmpeg on PATH");
        return;
    };
    std::io::Write::write_all(&mut to.stdin.take().unwrap(), &px).unwrap();
    assert!(to.wait().unwrap().success());
    let mut dec = super::RawDecoder::spawn(
        &film,
        30.0,
        false,
        None,
        None,
        None,
        Some((320, 32)),
        "gray",
        320 * 32,
    )
    .unwrap();
    let mut buf = vec![0; 320 * 32];
    assert!(dec.read_frame(&mut buf).unwrap());
    drop(dec);
    let _ = std::fs::remove_file(&film);
    let row = &buf[16 * 320..17 * 320];
    let dark = row.iter().filter(|v| **v < 125).count();
    assert_eq!(dark, 20, "{:?}", &row[290..320]);
    assert!(row[299] > 215 && row[300] < 35, "{:?}", &row[296..304]);
}

#[test]
fn a_seek_goes_in_before_the_input_and_paces_from_the_instant_it_names() {
    let of = |seek| {
        let v = Path::new("v.mp4");
        decode_args(v, 60.0, false, seek, None, None, Some((8, 6)), "nv12")
    };
    let (plain, sought) = (of(None), of(Some(4000)));
    let base = ["-v", "error", "-hwaccel", hardware()];
    let scale = "scale=8:6:flags=fast_bilinear";
    assert_eq!(plain[..4], base);
    assert_eq!(plain[4..8], ["-i", "v.mp4", "-r", "60.0000"]);
    assert_eq!(plain[10..12], ["-vf", scale]);
    assert_eq!(sought[..4], base);
    assert_eq!(sought[4..8], ["-ss", "4.0000", "-i", "v.mp4"]);
    let paced = format!("{scale},fps=fps=60.0000:start_time=0");
    assert_eq!(sought[10..12], ["-vf", &paced]);
    assert_eq!(sought[12..], plain[12..]);
}

#[test]
fn a_seek_between_two_pictures_does_not_pull_the_next_one_forward() {
    let film = std::env::temp_dir().join(format!("tcursor-seek-{}.mp4", std::process::id()));
    let made = crate::process::proc::ffcmd("ffmpeg")
        .args(["-y", "-v", "error", "-f", "lavfi", "-i"])
        .arg("color=c=black:s=64x64:r=2:d=2")
        .args(["-vf", "geq=lum='30+50*N':cb=128:cr=128"])
        .args(["-c:v", "libx264", "-qp", "0", "-pix_fmt", "yuv420p"])
        .arg(&film)
        .status();
    if !made.is_ok_and(|s| s.success()) {
        eprintln!("SKIPPED: no ffmpeg on PATH");
        return;
    }
    let bytes = 64 * 64 * 3 / 2;
    let mut dec = super::RawDecoder::spawn(
        &film,
        10.0,
        false,
        Some(300),
        None,
        None,
        None,
        "nv12",
        bytes,
    )
    .expect("decoder");
    let (mut buf, mut seen) = (vec![0u8; bytes], Vec::new());
    while dec.read_frame(&mut buf).expect("a frame") {
        seen.push(buf[0]);
    }
    drop(dec);
    let _ = std::fs::remove_file(&film);
    let from_1000ms = seen.iter().position(|&v| v == 130);
    assert_eq!(from_1000ms, Some(7), "{seen:?}");
    assert_eq!(seen.len(), 17, "{seen:?}");
}
