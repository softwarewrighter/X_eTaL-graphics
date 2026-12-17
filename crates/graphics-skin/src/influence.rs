//! A vertex's joints and weights, as glTF's JOINTS_0 and WEIGHTS_0 give
//! them, made whole (summing to 1) and laid out for the GPU.

use bytemuck::{Pod, Zeroable};

/// Up to four joints (indices into a skin's joints) and their weights,
/// which sum to 1; an unweighted joint is 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Influence {
    pub joints: [u32; 4],
    pub weights: [f32; 4],
}

impl Influence {
    /// `joints` weighted by `weights` (finite, not negative, not all 0),
    /// scaled to sum to 1.
    pub fn new(joints: [u32; 4], weights: [f32; 4]) -> Result<Influence, String> {
        let sum: f32 = weights.iter().sum();
        if weights.iter().any(|w| !w.is_finite() || *w < 0.0) || sum <= 0.0 {
            let list: Vec<String> = weights.iter().map(f32::to_string).collect();
            return Err(format!(
                "weights {}: a vertex needs a positive weight",
                list.join(" ")
            ));
        }
        let weights = weights.map(|w| w / sum);
        let joints = [0, 1, 2, 3].map(|k| if weights[k] > 0.0 { joints[k] } else { 0 });
        Ok(Influence { joints, weights })
    }
}
