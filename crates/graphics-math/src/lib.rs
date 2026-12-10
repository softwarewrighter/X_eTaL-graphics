//! Camera math and meshes for X_eTaL-graphics: right-handed, Y up,
//! depth 0..1 as wgpu expects. No GPU: everything is unit-tested.

mod blocks;
mod collide;
mod grid;
mod grid_mesh;
mod level;
mod mesh;

pub use blocks::{Block, Material, TEXELS_PER_METER, blocks_mesh, walk_blocks};
pub use graphics_camera::{
    Camera, CameraUniforms, FirstPerson, PITCH_LIMIT_DEG, Surface, View, Walk, cube_model,
    draw_order, look_at, mvp, perspective,
};
pub use grid::{CELL, Grid, WALL_HEIGHT};
pub use grid_mesh::grid_mesh;
pub use level::{DARK, Level, Sprite, SpriteKind};
pub use mesh::{Indices, Vertex, cube_mesh};
