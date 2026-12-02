//! Levels made of axis-aligned blocks (a floor, pillars, walls), built
//! into one mesh: the walk scene's level.

use glam::Vec3;

use crate::mesh::{FACES, Uv, Vertex, push_face};

/// Texels a meter: textures are 64 texels a side, so one repeats every
/// two meters, chunky as the early first-person games.
pub const TEXELS_PER_METER: f32 = 32.0;
pub(crate) const TEXTURE_SIDE: f32 = 64.0;

/// What a surface is made of: a layer of the texture array, in the
/// order of graphics-image's `Pattern::ALL`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Material {
    /// No texture: the color alone.
    #[default]
    Plain = 0,
    Brick = 1,
    Stone = 2,
    Planks = 3,
    Tiles = 4,
}

impl Material {
    /// The material with texture layer `code`, if there is one.
    pub fn from_code(code: u8) -> Option<Material> {
        [
            Material::Plain,
            Material::Brick,
            Material::Stone,
            Material::Planks,
            Material::Tiles,
        ]
        .into_iter()
        .find(|m| *m as u8 == code)
    }
}

/// An axis-aligned box of one color and material (the color tints the
/// material's texture).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub center: Vec3,
    /// Half its size along each axis.
    pub half: Vec3,
    pub color: [f32; 3],
    pub material: Material,
}

impl Block {
    pub fn new(center: Vec3, half: Vec3, color: [f32; 3]) -> Self {
        Block {
            center,
            half,
            color,
            material: Material::Plain,
        }
    }

    /// The block made of `material`.
    pub fn with(self, material: Material) -> Self {
        Block { material, ..self }
    }

    /// Whether `p` is inside the block (its surface included).
    pub fn contains(&self, p: Vec3) -> bool {
        ((p - self.center).abs() - self.half).max_element() <= 0.0
    }
}

/// Every block as one mesh: 24 vertices and 36 indices a block.
pub fn blocks_mesh(blocks: &[Block]) -> (Vec<Vertex>, Vec<u16>) {
    let mut mesh = (
        Vec::with_capacity(24 * blocks.len()),
        Vec::with_capacity(36 * blocks.len()),
    );
    for b in blocks {
        for (normal, _) in FACES {
            let surface = (
                b.color,
                b.material as u32,
                Uv::World(TEXELS_PER_METER / TEXTURE_SIDE),
            );
            push_face(&mut mesh, (b.center, b.half), normal, surface);
        }
    }
    mesh
}

/// Textured surfaces show their texture's own colors, a little tinted.
const FLOOR: [f32; 3] = [0.9, 0.9, 0.9];
const STONE: [f32; 3] = [1.0, 0.98, 0.94];
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const SLATE: [f32; 3] = [0.30, 0.40, 0.52];

/// The walk scene: a 30 by 30 tiled floor whose top is at height 0, a
/// ring of eight stone pillars around the center, a low brick wall
/// with a gap to the north, plank crates and one plain slate crate to
/// walk around. An original layout.
pub fn walk_blocks() -> Vec<Block> {
    let b = |x: f32, y: f32, z: f32, hx: f32, hy: f32, hz: f32, c, m| {
        Block::new(Vec3::new(x, y, z), Vec3::new(hx, hy, hz), c).with(m)
    };
    let mut blocks = vec![b(0.0, -0.25, 0.0, 15.0, 0.25, 15.0, FLOOR, Material::Tiles)];
    for i in 0..8 {
        let a = (i as f32 * 45.0 + 22.5).to_radians();
        let (x, z) = (a.sin() * 4.5, -a.cos() * 4.5);
        blocks.push(b(x, 1.5, z, 0.35, 1.5, 0.35, STONE, Material::Stone));
    }
    blocks.push(b(-5.5, 0.75, -10.0, 4.0, 0.75, 0.4, WHITE, Material::Brick));
    blocks.push(b(5.5, 0.75, -10.0, 4.0, 0.75, 0.4, WHITE, Material::Brick));
    blocks.push(b(-9.0, 0.5, 3.0, 0.5, 0.5, 0.5, WHITE, Material::Planks));
    blocks.push(b(-8.2, 0.4, 4.1, 0.4, 0.4, 0.4, WHITE, Material::Planks));
    blocks.push(b(8.5, 0.6, -2.0, 0.6, 0.6, 0.6, SLATE, Material::Plain));
    blocks.push(b(0.0, 0.3, 0.0, 1.0, 0.3, 1.0, STONE, Material::Stone));
    blocks
}
