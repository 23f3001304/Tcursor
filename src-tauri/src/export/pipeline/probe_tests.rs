use super::*;

fn seen(lines: &[&str]) -> Option<VideoInfo> {
    read_info(&lines.join("\r\n"))
}

#[test]
fn a_recording_is_read_the_way_its_recorder_wrote_it() {
    let mf = |h: &str| {
        let h = format!("height={h}");
        seen(&[
            "codec_name=h264",
            "width=1920",
            &h,
            "color_space=unknown",
            "TAG:encoder=AVC Coding",
        ])
        .map(|v| v.matrix)
    };
    assert_eq!(mf("1080"), Some(Matrix::Bt709));
    assert_eq!(
        mf("578"),
        Some(Matrix::Bt709),
        "measured: the first HD size"
    );
    assert_eq!(mf("576"), Some(Matrix::Bt601), "measured: the last SD size");
}

#[test]
fn ffmpegs_own_untagged_video_is_bt601_at_any_size() {
    let v = seen(&[
        "codec_name=h264",
        "width=1920",
        "height=1080",
        "color_space=unknown",
        "TAG:encoder=Lavc61.19.100 libx264",
    ]);
    assert_eq!(v.map(|v| v.matrix), Some(Matrix::Bt601));
}

#[test]
fn a_tag_wins_over_every_guess() {
    let v = seen(&[
        "codec_name=av1",
        "width=640",
        "height=360",
        "color_space=bt709",
    ])
    .expect("a stream");
    assert_eq!((v.w, v.h, v.matrix), (640, 360, Matrix::Bt709));
}

#[test]
fn no_stream_is_an_error_not_a_guess() {
    assert_eq!(seen(&[]), None);
    assert_eq!(seen(&["codec_name=h264"]), None);
}
