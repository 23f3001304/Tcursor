use crate::edit::art::part::film::Film;

// The pictures of the recording that a drawing can show, as they lie on the graphics card one after the other: the
// window as it is now, then the stills, then the webcam. Sizes are in any unit, only their proportions count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Films<'a> {
    pub window: [f32; 2],
    pub face: Option<[f32; 2]>,
    // The moments this drawing asks for, and where the first of them lies.
    pub moments: &'a [u32],
    pub first: usize,
    pub last: usize,
}

impl Default for Films<'_> {
    fn default() -> Self {
        Films {
            window: [16.0, 9.0],
            face: None,
            moments: &[],
            first: 1,
            last: 1,
        }
    }
}

impl Films<'_> {
    pub fn size(&self, f: Film) -> [f32; 2] {
        match f {
            Film::Cam => self.face.unwrap_or([16.0, 9.0]),
            _ => self.window,
        }
        .map(|v| v.max(1.0))
    }

    // Which picture it is, or none when there is no such one.
    pub fn nth(&self, f: Film) -> Option<usize> {
        match f {
            Film::Screen => Some(0),
            Film::Cam => self.face.map(|_| self.last),
            Film::Moment(ms) => {
                let at = self.moments.iter().position(|m| *m == ms)?;
                Some(self.first + at)
            }
        }
    }
}
