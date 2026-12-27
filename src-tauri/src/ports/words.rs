// A word somewhere in a picture, measured in its pixels from the top left.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

// Reads what is written in a picture, on this computer and without a network.
pub trait WordsPort: Send + Sync {
    // Blue first, four bytes a pixel. The words come in lines, and a picture that cannot be read has none.
    fn read(&self, px: &[u8], w: u32, h: u32) -> Vec<Vec<Word>>;
}
