use super::set::Laid;
use crate::edit::words::ink::Side;
use crate::export::looks::ink::letters::block::Block;
use crate::export::looks::ink::letters::fonts::cut::Axes;

// Cuts one letter anew and answers how much wider it has become, in ems.
fn recut(b: &mut Block, letter: usize, to: impl Fn(Axes) -> Axes) -> f32 {
    let l = &mut b.text.letters[letter];
    if l.piece.is_some() {
        return 0.0;
    }
    let (from, mut more) = (l.signs.start, 0.0);
    for k in l.signs.clone() {
        let sign = &mut b.text.signs[k];
        let was = sign.glyph;
        if was.cut.plain() {
            continue;
        }
        sign.glyph = was.recut(to(was.cut.axes()));
        if k == from {
            more = sign.glyph.wide - was.wide;
        } else {
            sign.x += more / 2.0;
        }
    }
    l.wide += more;
    more
}

// Gives every letter a cut of its own, by its place in the whole text from 0 to 1, and sets the lines anew around
// them: the left, the middle or the right of a line stays where it is.
pub fn run(all: &mut Laid, side: Side, to: impl Fn(Axes, f32) -> Axes) {
    let count: usize = all.all.iter().map(|p| p.block.text.letters.len()).sum();
    let last = count.saturating_sub(1).max(1) as f32;
    let mut before = 0;
    for b in all.all.iter_mut().map(|p| &mut p.block) {
        for row in 0..b.lines.len() {
            let on = b.lines[row].spots.clone();
            let mut order: Vec<usize> = on.clone().collect();
            order.sort_by(|i, j| b.spots[*i].x.total_cmp(&b.spots[*j].x));
            let mut shift = 0.0;
            for i in order {
                let letter = b.spots[i].letter;
                let u = (before + letter) as f32 / last;
                let more = recut(b, letter, |a| to(a, u)) * b.size;
                b.spots[i].x += shift;
                b.spots[i].wide += more;
                shift += more;
            }
            let back = match side {
                Side::Left => 0.0,
                Side::Middle => shift / 2.0,
                Side::Right => shift,
            };
            b.spots[on].iter_mut().for_each(|s| s.x -= back);
            b.lines[row].x -= back;
            b.lines[row].wide += shift;
        }
        b.wide = b.lines.iter().map(|l| l.wide).fold(0.0, f32::max);
        before += b.text.letters.len();
    }
}
