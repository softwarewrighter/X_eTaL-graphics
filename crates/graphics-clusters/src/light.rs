//! A point light: where it is, how far it reaches, its color.

/// A light shining every way from a point, fading to nothing at its
/// radius (meters); its color is linear r g b, its strength included.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointLight {
    pub position: [f32; 3],
    pub radius: f32,
    pub color: [f32; 3],
}

/// The Floats a light takes: x y z radius r g b.
const ROW: usize = 7;

impl PointLight {
    /// Lights from rows of 7 Floats (x y z radius r g b); the radius
    /// more than 0, the color not negative.
    pub fn from_rows(values: &[f64]) -> Result<Vec<PointLight>, String> {
        if !values.len().is_multiple_of(ROW) {
            return Err(format!(
                "lights: {} Floats, where it takes rows of 7 (x y z radius r g b)",
                values.len()
            ));
        }
        values
            .chunks(ROW)
            .enumerate()
            .map(|(k, row)| {
                let r = row.iter().map(|&v| v as f32).collect::<Vec<f32>>();
                if r[3].is_nan() || r[3] <= 0.0 {
                    return Err(format!(
                        "lights: light {}'s radius is {}: it must be more than 0",
                        k + 1,
                        row[3]
                    ));
                }
                if r[4..].iter().any(|&c| c.is_nan() || c < 0.0) {
                    return Err(format!(
                        "lights: light {}'s color must not be negative",
                        k + 1
                    ));
                }
                Ok(PointLight {
                    position: [r[0], r[1], r[2]],
                    radius: r[3],
                    color: [r[4], r[5], r[6]],
                })
            })
            .collect()
    }
}
