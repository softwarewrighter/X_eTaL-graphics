//! X_eTaL's arrays (Floats and Ints) checked and turned into what the
//! renderer takes. No GPU: every refusal is a message saying why.

mod instances;
mod level;
mod mesh;

pub use instances::{INSTANCE_FLOATS, InstanceRow, instances, rows_at};
pub use level::{cells, light, sprites};
pub use mesh::{FLAT_FLOATS, MESH_FLOATS, flat_vertices, indices, vertices};
