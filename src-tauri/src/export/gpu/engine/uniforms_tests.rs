use super::*;
use crate::export::gpu::stage::*;

#[test]
fn a_shrunk_recording_reads_the_smaller_copies_and_a_zoomed_one_does_not() {
    let mut s = Stage::new(64, 48, [0; 4], (solid(256, 192, [0; 4]), 256, 192));
    s.scene.screen = panel(0.0, 0.0, 64.0, 48.0, 1.0);
    let small = Uniforms::of(&s.frame(), 64, 48);
    assert_eq!(small.live_levels(), 3, "four texels a pixel");
    s.cam.scale = 4.0;
    let close = Uniforms::of(&s.frame(), 64, 48);
    assert_eq!(close.live_levels(), 1, "one texel a pixel");
}

#[test]
fn no_webcam_and_no_dissolve_switch_their_parts_off() {
    let mut s = Stage::new(64, 48, [0; 4], (solid(4, 4, [0; 4]), 4, 4));
    s.scene.camera = panel(0.0, 0.0, 10.0, 10.0, 1.0);
    let u = Uniforms::of(&s.frame(), 64, 48);
    assert_eq!(u.shape[3], 0.0, "no picture, no panel");
    assert_eq!(u.weight[..2], [1.0, 1.0], "all of the live one");
}

#[test]
fn the_block_matches_the_shaders_layout() {
    assert_eq!(std::mem::size_of::<Uniforms>(), 14 * 16);
}
