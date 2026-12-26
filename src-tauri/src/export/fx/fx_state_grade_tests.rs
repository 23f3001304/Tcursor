use super::*;
use crate::export::fx::fx_masks::MaskDraw;
use crate::export::fx::fxdraw::CpuFx;
use crate::export::grade::{params_of, seed_of, GradeParams};
use crate::settings::grade::{GradePreset, GradeSettings};

fn off() -> crate::settings::model::ClickFxSettings {
    let mut settings = fx(ClickFxStyle::Ripple, false);
    settings.enabled = false;
    settings
}

fn noir() -> Option<GradeParams> {
    let (exposure, contrast, vignette) = seed_of(GradePreset::Noir);
    params_of(&GradeSettings {
        preset: GradePreset::Noir,
        exposure,
        contrast,
        vignette,
    })
}

fn mask(x: f32) -> MaskDraw {
    MaskDraw {
        mn: [x, 10.0],
        mx: [x + 30.0, 40.0],
        r: 0.0,
        feather_px: 1.0,
        dim: 0.6,
        alpha: 1.0,
    }
}

fn applied(states: &[FxState], px: u8, w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![px; (w * h * 4) as usize];
    states.iter().for_each(|s| CpuFx.apply(&mut out, w, h, s));
    out
}

#[test]
fn a_grade_runs_with_click_animations_off_and_no_spotlight() {
    let states = passes(None, &off(), None, Vec::new(), noir());
    let out = applied(&states, 180, 32, 32);
    let mid = (16 * 32 + 16) * 4;
    assert_ne!(out[mid], 180, "the grade ran with every effect off");
    assert!(out[0] < out[mid], "and its vignette darkened the corner");
}

#[test]
fn a_frame_with_nothing_on_it_needs_no_pass_at_all() {
    assert!(passes(None, &off(), None, Vec::new(), None).is_empty());
}

#[test]
fn a_highlight_survives_click_animations_being_switched_off() {
    let states = passes(None, &off(), None, vec![mask(10.0)], None);
    let out = applied(&states, 200, 80, 60);
    let (inside, outside) = (out[(25 * 80 + 25) * 4], out[(55 * 80 + 5) * 4]);
    assert_eq!(inside, 200, "the highlight keeps its brightness");
    assert!(outside < 120, "everything outside it is dimmed: {outside}");
}

#[test]
fn highlights_past_the_limit_get_a_pass_of_their_own_and_none_is_lost() {
    let masks: Vec<_> = (0..19).map(|i| mask(i as f32)).collect();
    let states = passes(None, &off(), None, masks.clone(), noir());
    let counts: Vec<usize> = states.iter().map(|s| s.masks.len()).collect();
    assert_eq!(counts, [8, 3, 8]);
    assert_eq!(states[2].masks, masks[..8], "the first ones are on top");
    let graded: Vec<bool> = states.iter().map(|s| s.grade.is_some()).collect();
    assert_eq!(graded, [false, false, true], "graded once, at the end");
}
