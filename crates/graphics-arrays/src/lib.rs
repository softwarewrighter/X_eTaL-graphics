//! X_eTaL's arrays (Floats and Ints) checked and turned into what the
//! renderer takes, and the arrays the demos make. No GPU: every
//! refusal is a message saying why.

mod field;
mod instances;
mod level;
mod mesh;
mod transforms;

pub use field::{FIELD_GAP, field, field_eye, field_fog};
pub use instances::{INSTANCE_FLOATS, InstanceRow, instances, rows_at};
pub use level::{cells, light, sprites};
pub use mesh::{FLAT_FLOATS, MESH_FLOATS, flat_vertices, glow, indices, vertices};
pub use transforms::{Rows, TRANSFORM_FLOATS, TransformRow, row_bytes, transforms};
