use super::{Follower, Grey};
use crate::objects::film::{Seen, Writer};
use crate::objects::find::walk::Follow;
use anyhow::Result;

// Follows a card or a button and writes down where it is.
pub struct Boxed<'a> {
    pub out: &'a mut Writer,
    pub size: (i32, i32),
    pub rect: [f32; 4],
    pub follower: Option<Follower>,
}

impl Boxed<'_> {
    fn grey<'p>(&self, px: &'p [u8]) -> Grey<'p> {
        let (w, h) = self.size;
        Grey { px, w, h }
    }
}

impl Follow for Boxed<'_> {
    fn begin(&mut self, ms: u32, px: &[u8]) -> Result<()> {
        self.out.turn();
        self.follower = Some(Follower::new(self.grey(px), self.rect));
        Ok(self.out.add(ms, Seen::Box(self.rect))?)
    }

    fn next(&mut self, ms: u32, px: &[u8]) -> Result<()> {
        let pic = self.grey(px);
        let at = self.follower.as_mut().and_then(|f| f.next(pic));
        let ([x, y, w, h], (pw, ph)) = (self.rect, self.size);
        // One that has not moved lies exactly where it was drawn.
        let on = |v: i32, n: i32, own: f32| match v == (own * n as f32).round() as i32 {
            true => own,
            false => v as f32 / n as f32,
        };
        let seen = at.map_or(Seen::Nothing, |at| {
            Seen::Box([on(at.0, pw, x), on(at.1, ph, y), w, h])
        });
        Ok(self.out.add(ms, seen)?)
    }

    fn still(&mut self, ms: u32) {
        self.out.still(ms);
    }

    fn end(&mut self) -> Result<()> {
        Ok(())
    }
}
