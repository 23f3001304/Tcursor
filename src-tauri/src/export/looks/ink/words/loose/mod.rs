pub mod board;
pub mod decode;
pub mod fly;
pub mod wave;

pub const SIGNS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

// One of the signs, always the same for the same two numbers.
fn sign(i: usize, k: usize) -> char {
    let at = crate::export::looks::ink::kit::rnd(i, k as f32) * SIGNS.len() as f32;
    SIGNS.as_bytes()[(at as usize).min(SIGNS.len() - 1)] as char
}
