use crate::edit::effect::{EffectKind, EffectRegion};
use crate::edit::look::Look;
use crate::edit::made::parts::{Part, Pixels};
use crate::edit::made::Made;
use crate::edit::object::Only;
use crate::settings::model::ClickFxSettings;

// How wide its edge is when nobody has said it.
const SOFT: f32 = 4.0;
const WIDE: f32 = 200.0;

// A spotlight for one object is an effect for everything but it, so it is drawn as one. The others go on to follow
// the pointer.
pub fn split(effects: &[EffectRegion], fx: &ClickFxSettings) -> (Vec<EffectRegion>, Vec<Look>) {
    let own = |e: &&EffectRegion| e.kind == EffectKind::Spotlight && e.object.is_some();
    let (own, rest): (Vec<_>, Vec<_>) = effects.iter().partition(own);
    let looks = own.iter().filter(|_| fx.enabled);
    let rest = rest.into_iter().cloned().collect();
    (rest, looks.filter_map(|e| spot(e, fx)).collect())
}

fn spot(e: &EffectRegion, fx: &ClickFxSettings) -> Option<Look> {
    let dim = e.dim.unwrap_or(fx.spotlight_dim).clamp(0.0, 1.0);
    let secs = |ms: u32| ms as f32 / 1000.0;
    let dark = Pixels {
        gain: format!("1 - {dim} * p"),
        ..Pixels::default()
    };
    let made = Made {
        come: secs(e.fade_in_ms),
        go: secs(e.fade_out_ms),
        parts: vec![Part::Pixels(Box::new(dark))],
        ..Made::default()
    };
    Some(Look {
        id: e.id.clone(),
        look: made.on.look().into(),
        start_ms: e.start_ms,
        end_ms: e.end_ms,
        whole: false,
        flush: (false, false),
        strength: 1.0,
        set: Default::default(),
        rect: None,
        parts: Vec::new(),
        stills: Vec::new(),
        words: None,
        made: Some(Box::new(made)),
        art: None,
        stand: Default::default(),
        only: Some(Only {
            object: e.object.clone()?,
            rest: true,
            soft: e.feather.map_or(SOFT, |v| v * WIDE),
            ..Only::default()
        }),
        layer: e.layer,
    })
}

#[cfg(test)]
#[path = "spots_tests.rs"]
mod tests;
