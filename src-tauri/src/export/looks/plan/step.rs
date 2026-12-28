use super::numbers::Role;
use super::numbers::U;
use super::only::Why;
use crate::export::looks::ink::pen::own::Own;
use crate::export::looks::ink::pen::Ink;
use crate::export::looks::made::time::memory::Keeps;
use std::sync::Arc;

// One pass over the picture. Every pass reads the picture the one before it left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Draw {
    // Wallpaper, shadow and window, drawn anew in their new place.
    Scene,
    // A short dissolve between the picture as the recording has it and the one drawn anew.
    Join,
    // The webcam goes on top of everything that happens to the window.
    Camera,
    // The pointer, painted on the window's own picture.
    Hand,
    // The shape drawn last becomes the window's own picture, so the next shape holds it.
    Keep,
    // The picture as it is now is kept for the `Only` that follows.
    Aside {
        out: Out,
    },
    // What was drawn since `Aside` stays in the shape of an object alone, or everywhere but there. In a cut the
    // object goes from how it was to how it is by itself.
    Only {
        nth: usize,
        rest: bool,
        why: Why,
    },
    Fx {
        fx: &'static str,
        dabs: &'static str,
        many: u32,
    },
    Mesh {
        mesh: &'static str,
        verts: u32,
        count: u32,
    },
}

// The object with this shape, taken out until the `Only` that follows, so that an effect around it finds nothing of
// it: a blur would draw its colours far beyond its edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    Nothing,
    OfWindow(usize),
    OfPicture(usize),
}

pub struct Step {
    pub draw: Draw,
    pub u: Box<U>,
    pub ink: Option<Ink>,
    // The code of a written effect.
    pub own: Option<Arc<Own>>,
    // This pass joins the picture from before the change with the one after it.
    pub two: bool,
    // This pass draws a shape that stands inside another one, apart from the frame's own picture.
    pub inner: bool,
    // This pass draws the pointer, also while an effect has faded it out: nobody else may draw it then.
    pub pen: bool,
    // This pass puts the window somewhere, and the shapes on it go along.
    pub moves: bool,
    // What a written effect hands on from part to part, and from picture to picture.
    pub keeps: Keeps,
}

impl Step {
    pub(super) fn new(draw: Draw, u: U, role: Role) -> Step {
        Step {
            draw,
            u: Box::new(u),
            ink: None,
            own: None,
            two: false,
            inner: role.inner,
            pen: role.pen,
            moves: false,
            keeps: Keeps::default(),
        }
    }

    pub fn shapes(&self) -> bool {
        matches!(self.draw, Draw::Mesh { .. })
    }
}
