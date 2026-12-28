#[cfg(test)]
pub mod fake;
mod plan;
mod play;
mod reach;
mod shoot;
pub mod stage;
mod steps;
mod tell;
mod watch;

pub use plan::plan;
pub use play::{Kept, Player, Stop};
pub use shoot::{shoot, Done};
pub use tell::tell;
pub use watch::{Now, Watch, STOPPED};
