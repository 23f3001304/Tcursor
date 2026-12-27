use super::super::super::live::Live;
use super::super::super::places::Frame;
use super::super::skin::{stuff, tone};
use crate::edit::art::part::stage::Joint;
use crate::edit::art::part::Part;
use crate::export::looks::solid::{Place, Thing};
use crate::shelf::{self, Figure};

// The movement with this name, or the first one whose name has it in it.
pub fn act(m: &Figure, name: &str) -> Option<usize> {
    let name = name.trim().to_lowercase();
    if name.is_empty() {
        return None;
    }
    let all = || m.model.clips.iter().map(|c| c.name.to_lowercase());
    all()
        .position(|n| n == name)
        .or_else(|| all().position(|n| n.contains(&name)))
}

fn joint<'a>(p: &'a Part, name: &str) -> Option<&'a Joint> {
    let all = &p.solid.joints;
    all.get(name).or_else(|| {
        all.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|j| j.1)
    })
}

// A model in its box, around the middle of that with y up. It stands on the lower edge, as large as it fits, and
// what it plays begins again at its end.
pub fn things(p: &Part, l: &Live, [_, _, w, h]: Frame, t: f32) -> Vec<Thing> {
    let Some(m) = shelf::model(&p.asset) else {
        return Vec::new();
    };
    let [rw, rh] = m.size;
    let k = (w / rw.max(1e-6)).min(h / rh.max(1e-6));
    let on = Place::at([0.0, (rh * k - h) / 2.0, 0.0])
        .after(&Place::sized([k; 3]))
        .after(&m.fitted);
    // One unit of the stage in the model's own ones.
    let own = 1.0 / (k * m.fitted.column(0)[0]).max(1e-9);
    let moved = |name: &str| {
        let j = joint(p, name)?;
        let v = |n| l.or(n, 0.0);
        let at = [v(&j.x) * own, -v(&j.y) * own, v(&j.z) * own];
        let turned = Place::turned([-v(&j.tip), v(&j.flip), -v(&j.turn)]);
        let size = Place::sized([l.or(&j.scale, 1.0).max(1e-3); 3]);
        Some(Place::at(at).after(&turned).after(&size))
    };
    let clip = act(&m, &p.solid.act);
    let secs = clip.map_or(0.0, |c| m.model.clips[c].secs);
    let t = if secs > 0.0 { t.max(0.0) % secs } else { 0.0 };
    let mut all = m.model.things(clip, t, &moved);
    for t in &mut all {
        t.place = on.after(&t.place);
        if p.fill.is_some() {
            let (tone, alpha) = tone(l, p.fill.as_ref(), "accent");
            (t.skin.tone, t.skin.picture) = (tone, None);
            t.skin.alpha *= alpha;
        }
        if let Some(s) = p.solid.stuff {
            t.skin = stuff(s, t.skin.clone());
        }
        t.skin.glow = t.skin.glow.max(p.glow * 1.5);
    }
    all
}
