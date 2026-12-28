mod glb;
mod png;

pub use glb::glb;
pub use png::png;

// What the press agencies' standard calls something that a trained model made. Programs that show or sort
// pictures look for exactly this.
const SOURCE: &str = "http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia";
const TOOL: &str = "TCursor";

#[cfg(test)]
#[path = "mark_tests.rs"]
mod tests;
