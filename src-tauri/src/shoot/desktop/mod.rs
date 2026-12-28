// A demo in a window that is open on the desktop, with the real pointer. INVARIANT: only the window the person
// named, only after they pressed Start, and any movement of their own ends it at once.
mod closed;
#[cfg(test)]
mod fake;
mod film;
mod window;

pub use film::{film, propose};
pub use window::YOURS;
