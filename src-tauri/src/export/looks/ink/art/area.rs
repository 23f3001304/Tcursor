use super::live::Live;
use super::part::due::{laid, rowed};
use super::places::frame;
use super::unit;
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::row::Row;
use crate::edit::art::Art;

// A moment at which everything has come and nothing has left.
const T: f32 = 60.0;
const LEN: f32 = 120.0;

// The room its parts take at rest, as left, top, right and bottom in parts of what it lies on: a page of this
// size, or the window.
pub fn area(art: &Art, page: [f32; 2]) -> [f32; 4] {
    let art = &*art.on(page);
    let l = Live::of(art, T, LEN);
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for p in art.parts.iter().filter(|p| p.kind != Kind::Link) {
        let rows: &[Row] = p
            .many
            .as_ref()
            .filter(|m| !m.data.is_empty())
            .map_or(&[], |m| art.table(&m.data));
        let l = l.reads(p).over(p, rows);
        let n = p.many.as_ref().map_or(1, |m| m.count(rows));
        let all: Vec<Option<&Row>> = match &p.many {
            Some(m) => rowed(m, rows).collect(),
            None => vec![None],
        };
        for (i, row) in all.into_iter().enumerate() {
            let own = if p.many.is_some() {
                l.copy(i, row, n)
            } else {
                l
            };
            let at = frame(p, &own);
            let [dx, dy] = p.many.as_ref().map_or([0.0; 2], |m| laid(m, i, n, at));
            let [x, y, w, h] = at;
            b = [
                b[0].min(x + dx),
                b[1].min(y + dy),
                b[2].max(x + dx + w),
                b[3].max(y + dy + h),
            ];
        }
    }
    if b[2] <= b[0] || b[3] <= b[1] {
        b = [0.0, 0.0, art.size[0], art.size[1]];
    }
    let k = unit(art, page);
    let on = |i: usize, v: f32| {
        let v = 0.5 + (v - art.size[i] / 2.0) * k / page[i].max(1e-3);
        v.clamp(0.0, 1.0)
    };
    [on(0, b[0]), on(1, b[1]), on(0, b[2]), on(1, b[3])]
}
