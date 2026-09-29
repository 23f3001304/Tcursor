use crate::edit::effect::{
    DEFAULT_BLUR, DEFAULT_MASK_FEATHER, DEFAULT_MASK_ROUNDNESS, DEFAULT_PIXEL, STRENGTH_RANGE,
};
use crate::edit::model::{EffectKind, EffectRegion};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrivacyMask {
    pub mn: [f32; 2],
    pub mx: [f32; 2],
    pub r: f32,
    pub feather_px: f32,
    pub amount_px: f32,
    pub pixelate: bool,
}

pub fn strength_at(e: &EffectRegion, t: u32) -> f32 {
    let ramp = |d: u32, len: u32| {
        if len == 0 {
            0.0
        } else {
            (1.0 - d as f32 / len as f32).clamp(0.0, 1.0)
        }
    };
    if t < e.start_ms {
        ramp(e.start_ms - t, e.fade_in_ms)
    } else if t < e.end_ms {
        1.0
    } else {
        ramp(t - e.end_ms, e.fade_out_ms)
    }
}

pub fn privacy_at(effects: &[EffectRegion], sw: u32, sh: u32, t: u32) -> Vec<PrivacyMask> {
    let mut live: Vec<(u32, usize, &EffectRegion)> = effects
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e.kind, EffectKind::Blur | EffectKind::Pixelate))
        .map(|(i, e)| (e.layer, i, e))
        .collect();
    live.sort_by_key(|(layer, i, _)| (*layer, *i));
    live.into_iter()
        .filter_map(|(_, _, e)| one(e, sw as f32, sh as f32, strength_at(e, t)))
        .collect()
}

fn one(e: &EffectRegion, w: f32, h: f32, k: f32) -> Option<PrivacyMask> {
    let rect = e.rect?;
    if k <= 0.0 {
        return None;
    }
    let mut mn = [(rect[0] * w).clamp(0.0, w), (rect[1] * h).clamp(0.0, h)];
    let mut mx = [
        ((rect[0] + rect[2]) * w).clamp(0.0, w),
        ((rect[1] + rect[3]) * h).clamp(0.0, h),
    ];
    let short = (mx[0] - mn[0]).min(mx[1] - mn[1]);
    if short < 1.0 {
        return None;
    }
    let r = short
        * e.roundness
            .unwrap_or(DEFAULT_MASK_ROUNDNESS)
            .clamp(0.0, 0.5);
    let feather_px = h * e.feather.unwrap_or(DEFAULT_MASK_FEATHER).max(0.0);
    let past = r + feather_px + 1.0;
    for (i, size) in [w, h].into_iter().enumerate() {
        if mn[i] <= 1.0 {
            mn[i] = -past;
        }
        if mx[i] >= size - 1.0 {
            mx[i] = size + past;
        }
    }
    let pixelate = e.kind == EffectKind::Pixelate;
    let full = h * e
        .strength
        .unwrap_or(if pixelate {
            DEFAULT_PIXEL
        } else {
            DEFAULT_BLUR
        })
        .clamp(STRENGTH_RANGE.0, STRENGTH_RANGE.1);
    Some(PrivacyMask {
        mn,
        mx,
        r,
        feather_px,
        amount_px: if pixelate {
            1.0 + (full - 1.0).max(0.0) * k
        } else {
            full * k
        },
        pixelate,
    })
}

#[cfg(test)]
#[path = "privacy_tests.rs"]
mod tests;
