//! How a lit thing's surface answers the light (try-3D-modelling-engines' ask T6, as
//! glTF's metal-roughness material): the light it gives off, how metal
//! and how rough it is, and how opaque. Plain surfaces (no material
//! given) keep the diffuse lighting every scene had before; a material
//! turns on metal-roughness shading. Translucent things are drawn after
//! the opaque ones, the farthest first.

/// A lit thing's surface; the default is plain, opaque and dark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// Light given off (linear r g b), added after the lighting.
    pub glow: [f32; 3],
    /// 0 a dielectric, 1 a metal.
    pub metallic: f32,
    /// 0 a mirror, 1 fully rough.
    pub roughness: f32,
    /// 1 opaque; below it blended over what is behind.
    pub alpha: f32,
    /// Metal-roughness shading (a material was given), else diffuse.
    pub shaded: bool,
}

impl Default for Surface {
    fn default() -> Self {
        Surface {
            glow: [0.0; 3],
            metallic: 0.0,
            roughness: 1.0,
            alpha: 1.0,
            shaded: false,
        }
    }
}

impl Surface {
    /// Take a material: metallic, roughness, and optionally alpha (each
    /// 0 to 1), checked; a refused one changes nothing.
    pub fn set_material(&mut self, values: &[f64]) -> Result<(), String> {
        if !(2..=3).contains(&values.len()) {
            return Err(format!(
                "material: {} Floats, where it takes 2 or 3 (metallic roughness, then alpha; each 0 to 1)",
                values.len()
            ));
        }
        if !values.iter().all(|v| (0.0..=1.0).contains(v)) {
            let text: Vec<String> = values.iter().map(|v| v.to_string()).collect();
            return Err(format!(
                "material: {}: each must be a number from 0 to 1",
                text.join(" ")
            ));
        }
        self.metallic = values[0] as f32;
        self.roughness = values[1] as f32;
        self.alpha = values.get(2).map_or(1.0, |&a| a as f32);
        self.shaded = true;
        Ok(())
    }

    /// Whether it is drawn blended, after the opaque things.
    pub fn translucent(&self) -> bool {
        self.alpha < 1.0
    }
}

/// The order to draw things in, each (translucent, center): the opaque
/// ones as given, then the translucent ones from the farthest from
/// `eye` to the nearest, so each blends over what is behind it.
pub fn draw_order(things: &[(bool, [f32; 3])], eye: [f32; 3]) -> Vec<usize> {
    let far = |c: [f32; 3]| (0..3).map(|i| (c[i] - eye[i]).powi(2)).sum::<f32>();
    let mut order: Vec<usize> = (0..things.len()).filter(|&k| !things[k].0).collect();
    let mut glass: Vec<usize> = (0..things.len()).filter(|&k| things[k].0).collect();
    glass.sort_by(|&a, &b| far(things[b].1).total_cmp(&far(things[a].1)));
    order.extend(glass);
    order
}
