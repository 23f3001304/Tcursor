use super::*;

#[test]
fn the_preview_copy_says_which_colours_it_holds() {
    let small = proxy_filter(720, 1.0, Matrix::Bt601);
    assert!(small.starts_with("scale=-2:720,setparams=colorspace=smpte170m"));
    let late = proxy_filter(480, 2.0, Matrix::Bt709);
    assert!(late.starts_with("scale=-2:480,setpts=2.000000*PTS,setparams=colorspace=bt709"));
}
