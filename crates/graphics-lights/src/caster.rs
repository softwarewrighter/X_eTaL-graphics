//! What a thing that casts shadows gives the shadow passes: its own
//! bind group (whose camera uniforms place it in the world), its
//! vertices and indices, and its instance rows if it is a set.

pub struct Caster<'a> {
    /// The thing's group 0 (Materials::layout's), for its model matrix.
    pub group: &'a wgpu::BindGroup,
    pub vertices: &'a wgpu::Buffer,
    pub indices: (&'a wgpu::Buffer, wgpu::IndexFormat),
    pub index_count: u32,
    /// A set's rows, whether they are full transforms, how many.
    pub rows: Option<(&'a wgpu::Buffer, bool, u32)>,
}
