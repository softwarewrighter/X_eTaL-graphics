//! What a frame has besides the things it draws, as the operations
//! keep them: sets of point lights (a frame lists at most one), skies
//! and sprays, each made from rows of Floats and named by an id.

mod lighting;
mod stage;
mod staging;

pub use stage::Stage;
pub use staging::Staging;
