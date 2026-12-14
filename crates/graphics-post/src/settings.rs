//! How a frame is finished: its exposure, how much bloom, how much
//! ambient occlusion; and what composite.wgsl reads of them.

use bytemuck::{Pod, Zeroable};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// What the light is scaled by before it is tonemapped (1 as lit).
    pub exposure: f32,
    /// The share of the frame that is its bloom (0 none; 0.04 a halo).
    pub bloom: f32,
    /// How much ambient occlusion darkens it (0 not at all, 1 fully).
    pub occlusion: f32,
}

impl Settings {
    /// The settings from 3 Floats: exposure (more than 0), bloom and
    /// occlusion (0 to 1).
    pub fn of(row: &[f64]) -> Result<Settings, String> {
        if row.len() != 3 {
            return Err(format!(
                "post: {} Floats, where it takes 3 (exposure, bloom, occlusion)",
                row.len()
            ));
        }
        let [exposure, bloom, occlusion] = [row[0], row[1], row[2]];
        if exposure.is_nan() || exposure <= 0.0 {
            return Err(format!(
                "post: the exposure {exposure}: it must be more than 0"
            ));
        }
        for (name, v) in [("bloom", bloom), ("occlusion", occlusion)] {
            if !(0.0..=1.0).contains(&v) {
                return Err(format!("post: the {name} {v}: it must be from 0 to 1"));
            }
        }
        Ok(Settings {
            exposure: exposure as f32,
            bloom: bloom as f32,
            occlusion: occlusion as f32,
        })
    }
}

/// composite.wgsl's Finish.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct Finish {
    settings: [f32; 4],
    levels: [f32; 4],
}

impl Finish {
    /// `settings` (None: copied as it is) over `levels` of bloom
    /// (levels unused when copied, so every copy is the same).
    pub(crate) fn new(settings: Option<Settings>, levels: usize) -> Finish {
        let (settings, levels) = match settings {
            Some(s) => ([s.exposure, s.bloom, s.occlusion, 1.0], levels),
            None => ([1.0, 0.0, 0.0, 0.0], 1),
        };
        Finish {
            settings,
            levels: [levels as f32, 0.0, 0.0, 0.0],
        }
    }
}
