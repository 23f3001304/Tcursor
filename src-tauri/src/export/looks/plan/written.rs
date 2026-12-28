use super::told::Told;
use crate::edit::words::Words;
use crate::export::looks::core::state::Now;
use crate::export::looks::ink::pen::{Ink, Page, Pen};
use crate::export::looks::made::letters;

// What a look puts on its sheet of ink: the letters of the word its effect has, or else its text. `own` takes
// the place of that text, and `out` is the size of the picture in pixels.
pub fn written(t: &Told, own: Option<&Words>, page: Page, out: [f32; 2]) -> Option<Ink> {
    let made = t.live.look.made.as_deref();
    if let Some(word) = made.and_then(|m| letters::laid(m, out)) {
        return Some(word.sheet(page));
    }
    t.live.gear.ink.map(|write| {
        let mut pen = Pen::new(page);
        if t.state.stand.is_none() {
            pen.stand(&t.live.look.stand);
        }
        let now = t.now();
        let free = own.or(now.free);
        write(&mut pen, &Now { free, ..now }, &t.state);
        pen.done()
    })
}
