use crate::edit::art::num::Num;
use crate::edit::art::part::Part;
use crate::edit::art::{Art, Fit};
use crate::export::looks::ink::art::unit;

pub const PAGE: [f32; 2] = [1920.0, 1080.0];

// A drawing, or one that lies in it: how many pixels one of its units is on a page 1080 high, and how many seconds
// later than the outer one it begins.
pub struct Sheet<'a> {
    pub art: &'a Art,
    pub k: f32,
    pub late: f32,
}

fn into<'a>(s: Sheet<'a>, out: &mut Vec<Sheet<'a>>) {
    let long = |n: &Option<Num>| n.as_ref().and_then(Num::fixed);
    let own = |p: &'a Part| {
        let art = p.art.as_deref()?;
        let [w, h] = [&p.w, &p.h].map(long);
        let size = match (art.fit, w, h) {
            (Fit::Page, Some(w), Some(h)) => art.on([w, h]).size,
            _ => art.size,
        };
        let [kw, kh] = [w.map(|w| w / size[0]), h.map(|h| h / size[1])];
        let k = kw.unwrap_or(1.0).min(kh.unwrap_or(f32::MAX));
        let late = p.come.as_ref().map_or(0.0, |m| m.at.secs);
        Some(Sheet {
            art,
            k: s.k * k,
            late: s.late + late,
        })
    };
    let inner: Vec<Sheet> = s.art.all().into_iter().filter_map(own).collect();
    out.push(s);
    inner.into_iter().for_each(|s| into(s, out));
}

pub fn sheets(art: &Art) -> Vec<Sheet<'_>> {
    let mut out = Vec::new();
    let k = unit(art, PAGE);
    into(Sheet { art, k, late: 0.0 }, &mut out);
    out
}
