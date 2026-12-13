//! One frame's things, as the operations draw them: what each is and
//! needs (a camera, for lit things), uploading its uniforms, the order
//! they go in (opaque as given, then translucent ones the farthest
//! first), and recording them into a pass. A node tree is drawn as its
//! sets, each sorted on its own.

mod cast;
mod item;

pub use cast::{cast, casters};
pub use item::{Item, ordered, update_all};
