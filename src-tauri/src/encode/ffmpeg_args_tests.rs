use super::*;

const HD: (u32, u32) = (1920, 1080);

fn mp4(encoder: &str, size: (u32, u32), fps: u64, crf: u8) -> Vec<String> {
    export_args(Format::Mp4, encoder, size, fps, crf, Pixels::Nv12, "o.mp4")
}

fn has(a: &[String], flag: &str, value: &str) -> bool {
    a.windows(2).any(|w| w == [flag, value])
}

fn rate_of(a: &[String]) -> u64 {
    let i = a.iter().position(|s| s == "-b:v").expect("a bitrate");
    a[i + 1].parse().expect("in bits a second")
}

#[test]
fn encoders_with_a_quality_number_get_the_chosen_one() {
    assert!(has(&mp4("libx264", HD, 60, 24), "-crf", "24"));
    let nv = mp4("h264_nvenc", HD, 60, 18);
    assert!(has(&nv, "-cq", "18"));
    assert!(has(&nv, "-b:v", "0"), "no flat rate may cap a 4K export");
}

#[test]
fn the_quality_choice_reaches_every_other_encoder_too() {
    for enc in ["h264_qsv", "h264_amf", "h264_mf", "some_unknown_encoder"] {
        let (high, low) = (mp4(enc, HD, 60, 18), mp4(enc, HD, 60, 30));
        assert_eq!(rate_of(&high), 4 * rate_of(&low), "{enc}");
    }
}

#[test]
fn the_rate_follows_the_picture_and_the_frame_rate() {
    assert_eq!(bitrate(HD, 60, 24), 12_000_000);
    let uhd = bitrate((3840, 2160), 60, 24);
    assert!((30_000_000..48_000_000).contains(&uhd), "{uhd}");
    assert!(bitrate(HD, 30, 24) < 12_000_000);
    assert_eq!(bitrate((2, 2), 1, 51), 1_000_000, "never starved");
}

#[test]
fn the_colours_are_named_on_both_sides_of_the_encoder() {
    for (f, e) in [(Format::Mp4, "libx264"), (Format::WebM, "")] {
        let a = export_args(f, e, HD, 60, 24, Pixels::Nv12, "o");
        let i = a.iter().position(|s| s == "-i").expect("an input");
        for side in [&a[..i], &a[i..]] {
            assert!(has(side, "-colorspace", "bt709"), "{f:?}: {side:?}");
            assert!(has(side, "-color_range", "tv"), "{f:?}: {side:?}");
        }
    }
}

#[test]
fn webm_uses_constant_quality_vp9_on_every_core() {
    let a = export_args(Format::WebM, "", HD, 30, 22, Pixels::Nv12, "o.webm");
    assert!(has(&a, "-c:v", "libvpx-vp9") && has(&a, "-crf", "22"));
    assert!(has(&a, "-b:v", "0") && has(&a, "-row-mt", "1"));
}

#[test]
fn gif_is_fed_whole_colour_and_makes_its_own_palette() {
    let a = export_args(Format::Gif, "", (320, 240), 15, 24, Pixels::Bgra, "o.gif");
    assert!(has(&a, "-pixel_format", "bgra") && has(&a, "-loop", "0"));
    assert!(a
        .iter()
        .any(|s| s.contains("stats_mode=single") && s.contains("paletteuse=new=1")));
    assert!(!a.iter().any(|s| s == "-pix_fmt" || s == "-colorspace"));
}

#[test]
fn every_format_reads_raw_frames_and_ends_with_the_output_path() {
    for (f, e) in [(Format::Mp4, "libx264"), (Format::WebM, "")] {
        let a = export_args(f, e, (100, 100), 30, 24, Pixels::Nv12, "OUT");
        assert_eq!(a.last().map(String::as_str), Some("OUT"));
        assert_eq!(a[0], "-y");
        assert!(has(&a, "-video_size", "100x100") && has(&a, "-pixel_format", "nv12"));
    }
}
