//! Shadow passes: before a frame's pass, what casts shadows (each
//! Caster: a lit mesh, a set of instances) is drawn, depth only, into
//! every layer of the lights' shadow maps (the sun's cascades, the
//! casting lights' faces), each layer seen through its own matrix.

mod cast;
mod pipelines;

pub use cast::Shadows;
