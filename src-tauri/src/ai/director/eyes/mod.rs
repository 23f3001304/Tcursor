use crate::ai::screen::Area;
use crate::edit::model::EditDoc;
use crate::edit::object::Object;
use crate::objects::find::Glimpse;
use crate::ports::words::Word;

pub mod lit;
pub mod live;
mod shapes;
pub mod sheet;

// One picture, blue first, four bytes a pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

impl Frame {
    pub fn flat(w: u32, h: u32, bgr: [u8; 3]) -> Self {
        let one = [bgr[0], bgr[1], bgr[2], 255];
        Self {
            w,
            h,
            px: one.repeat((w * h) as usize),
        }
    }
}

// How the AI sees a recording. A trait so that the tools can be tested without films.
pub trait Eyes: Send {
    // The recorded screen itself, at a moment of the recording.
    fn recording(&mut self, at_ms: u32) -> Result<Frame, String>;

    // The finished picture of a draft, at a moment of the finished video.
    fn draft(&mut self, doc: &EditDoc, out_ms: u32) -> Result<Frame, String>;

    // What an object looks like at its moment. `corners`: how round a box is shall be read off the picture.
    fn object(&mut self, _o: &Object, _corners: bool) -> Result<Glimpse, String> {
        Err("There is no recording to look at.".into())
    }

    // Begins to look for the shapes of these objects, beside everything else.
    fn follow(&mut self, _all: &[Object]) {}

    // What a picture of the draft could not show yet, in whole sentences.
    fn missed(&mut self) -> Vec<String> {
        Vec::new()
    }

    // Several moments of the recording at once.
    fn recordings(&mut self, at_ms: &[u32]) -> Vec<Result<Frame, String>> {
        at_ms.iter().map(|&t| self.recording(t)).collect()
    }

    // The recording from begin to end in small pictures, one every so often.
    fn film(&mut self, _step_ms: u32, _each: &mut dyn FnMut(u32, Frame)) {}

    // Small pictures of the finished video of a draft, one after the other.
    fn finished(&mut self, _doc: &EditDoc, _at_ms: &[u32], _each: &mut dyn FnMut(u32, Frame)) {}

    // The words written in a picture, line by line.
    fn read(&self, _f: &Frame) -> Vec<Vec<Word>> {
        Vec::new()
    }

    // Where the recorded picture lies in the finished one of a draft, before any zoom.
    fn window(&mut self, _doc: &EditDoc, _out_ms: u32) -> Option<Area> {
        None
    }
}
