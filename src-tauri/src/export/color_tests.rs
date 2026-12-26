use super::*;

const ALL: [Matrix; 3] = [Matrix::Bt601, Matrix::Bt709, Matrix::Bt2020];

fn solid(px: [u8; 4], w: u32, h: u32) -> Vec<u8> {
    px.repeat((w * h) as usize)
}

#[test]
fn black_and_white_are_the_same_in_every_matrix() {
    for m in ALL {
        assert_eq!(yuv_to_rgb(m, 16.0, 128.0, 128.0), (0, 0, 0), "{m:?}");
        assert_eq!(yuv_to_rgb(m, 235.0, 128.0, 128.0), (255, 255, 255), "{m:?}");
    }
}

#[test]
fn a_recorded_patch_comes_back_in_its_own_colour() {
    for (want, yuv) in [
        ((0xe0, 0x3c, 0x31), (97.0, 107.0, 200.0)),
        ((0x28, 0xb4, 0x50), (139.0, 98.0, 71.0)),
        ((0x28, 0x5a, 0xe6), (93.0, 194.0, 100.0)),
    ] {
        let got = yuv_to_rgb(Matrix::Bt709, yuv.0, yuv.1, yuv.2);
        let off = [
            got.0 as i32 - want.0,
            got.1 as i32 - want.1,
            got.2 as i32 - want.2,
        ];
        assert!(off.iter().all(|d| d.abs() <= 4), "{got:?}, want {want:?}");
    }
}

#[test]
fn a_solid_colour_goes_there_and_back() {
    let (w, h) = (8u32, 6u32);
    for px in [
        [20u8, 60, 200, 255],
        [200, 200, 200, 255],
        [0, 128, 255, 255],
        [10, 10, 10, 255],
    ] {
        let there = bgra_to_nv12(&solid(px, w, h), w, h);
        assert_eq!(there.len(), (w * h * 3 / 2) as usize);
        let back = nv12_to_bgra(&there, w, h, Matrix::Bt709);
        for p in back.chunks_exact(4) {
            let near = |i: usize| (p[i] as i32 - px[i] as i32).abs() <= 4;
            assert!((0..4).all(near), "{px:?} became {p:?}");
        }
    }
}

#[test]
fn an_untagged_video_is_read_by_who_wrote_it() {
    let of = |tag, codec, writer, h| matrix_of(tag, codec, writer, h);
    assert_eq!(of("bt709", "h264", "Lavc62", 480), Matrix::Bt709);
    assert_eq!(of("smpte170m", "h264", "AVC Coding", 1080), Matrix::Bt601);
    assert_eq!(of("bt2020nc", "hevc", "", 2160), Matrix::Bt2020);
    assert_eq!(of("unknown", "h264", "AVC Coding", 1080), Matrix::Bt709);
    assert_eq!(of("unknown", "h264", "AVC Coding", 576), Matrix::Bt601);
    assert_eq!(
        of("", "h264", "Lavc62.11.100 h264_nvenc", 1080),
        Matrix::Bt601
    );
    assert_eq!(of("unknown", "av1", "", 1080), Matrix::Bt601);
}

#[test]
fn colour_samples_sit_on_the_left_pixel_of_each_pair() {
    let (w, h) = (8u32, 2u32);
    let mut px = solid([0, 0, 0, 255], w, h);
    for y in 0..2 {
        let i = (y * 8 + 4) * 4;
        px[i..i + 4].copy_from_slice(&[0, 0, 255, 255]);
    }
    let nv = bgra_to_nv12(&px, w, h);
    let v: Vec<u8> = (0..4).map(|i| nv[16 + i * 2 + 1]).collect();
    assert_eq!((v[0], v[1], v[3]), (128, 128, 128), "{v:?}");
    assert!(v[2] > 180, "half the weight is the red one: {v:?}");
}

#[test]
#[ignore]
fn matches_ffmpeg_bgra() {
    use std::process::Command;
    let folder = std::env::var("TCURSOR_REC").expect("set TCURSOR_REC to a recording folder");
    let video = std::path::Path::new(&folder).join("video.mp4");
    let v = crate::export::pipeline::probe::probe_video(&video).expect("probe");
    let grab = |filter: &str, pix: &str| -> Vec<u8> {
        Command::new("ffmpeg")
            .args(["-v", "error", "-i"])
            .arg(&video)
            .args(["-vf", filter, "-frames:v", "1", "-f", "rawvideo"])
            .args(["-pix_fmt", pix, "pipe:1"])
            .output()
            .expect("ffmpeg")
            .stdout
    };
    let same = "scale=in_color_matrix=bt709:flags=accurate_rnd+full_chroma_int+bilinear";
    let reference = grab(same, "bgra");
    let ours = nv12_to_bgra(&grab("null", "nv12"), v.w, v.h, v.matrix);
    assert_eq!(reference.len(), ours.len());
    let d = reference.iter().zip(&ours);
    let sum: u64 = d.map(|(a, b)| a.abs_diff(*b) as u64).sum();
    let mean = sum as f64 / (reference.len() as f64 * 0.75);
    eprintln!("nv12_to_bgra vs ffmpeg: mean difference {mean:.3}");
    assert!(mean < 1.0, "mean difference {mean}");
}
