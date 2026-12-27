pub mod draw;
mod light;
pub mod model;
mod picture;
pub mod place;
pub mod scene;
pub mod shapes;

pub use draw::picture;
pub use model::Model;
pub use place::Place;
pub use scene::{Eye, Ground, Lamp, Mesh, Picture, Scene, Skin, Thing};

#[cfg(test)]
#[path = "solid_tests.rs"]
mod tests;
