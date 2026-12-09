//! A graphics window's input, for the graphics extension (which
//! re-exports it as `input`): its surface made on the main thread, and
//! what it hears turned into the events and controls its program reads.

mod input;

pub use input::{Made, Shared, key_name, make};
