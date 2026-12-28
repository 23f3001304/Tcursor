pub mod cut;
pub mod draw;
mod last;
mod light;
pub mod model;
mod picture;
pub mod place;
pub mod ray;
pub mod scene;
pub mod shapes;

pub use draw::{part, picture, Window};
pub use light::grain::Grain;
pub use model::Model;
pub use place::Place;
pub use scene::{Cove, Eye, Focus, Ground, Lamp, Mesh, Picture, Scene, Skin, Thing};

#[cfg(test)]
#[path = "solid_tests.rs"]
mod tests;
