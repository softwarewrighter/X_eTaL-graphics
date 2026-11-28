//! Golden images: `NAME.png`, overridden for one backend family by
//! `NAME.BACKEND.png` when rasterization differs beyond tolerance.

use std::path::PathBuf;

use crate::{Rgba8, Tolerance, compare, diff_image, load_png, save_png};

/// Where goldens live, where failures go, and whether to bless.
pub struct Golden {
    dir: PathBuf,
    work: PathBuf,
    bless: bool,
}

impl Golden {
    pub fn new(dir: PathBuf, work: PathBuf, bless: bool) -> Self {
        Golden { dir, work, bless }
    }

    /// Check `actual` against the golden for `name` on `backend`; with
    /// bless, write it instead (to the override if there is one).
    pub fn check(
        &self,
        name: &str,
        backend: &str,
        actual: &Rgba8,
        tol: Tolerance,
    ) -> Result<(), String> {
        let path = self.golden_path(name, backend);
        if self.bless {
            return save_png(actual, &path);
        }
        let artifact = |kind: &str| self.work.join(format!("{name}.{backend}.{kind}.png"));
        if !path.exists() {
            save_png(actual, &artifact("actual"))?;
            return Err(format!(
                "no golden {} (actual in {}; rerun with XETAL_GFX_BLESS=1 to create it, then review)",
                path.display(),
                artifact("actual").display()
            ));
        }
        let expected = load_png(&path)?;
        let c = compare(&expected, actual, tol);
        if c.passed() {
            return Ok(());
        }
        save_png(actual, &artifact("actual"))?;
        if !c.size_mismatch {
            save_png(&diff_image(&expected, actual, tol), &artifact("diff"))?;
        }
        Err(format!(
            "{} does not match {}: {} (actual and diff in {})",
            name,
            path.display(),
            summary(&expected, actual, &c),
            self.work.display()
        ))
    }

    fn golden_path(&self, name: &str, backend: &str) -> PathBuf {
        let own = self.dir.join(format!("{name}.{backend}.png"));
        if own.exists() {
            own
        } else {
            self.dir.join(format!("{name}.png"))
        }
    }
}

fn summary(expected: &Rgba8, actual: &Rgba8, c: &crate::Comparison) -> String {
    if c.size_mismatch {
        return format!("size {} is not {}", actual.size, expected.size);
    }
    format!(
        "{} of {} pixels differ by more than {} (max difference {}, budget {})",
        c.differing,
        expected.size.pixels(),
        c.tolerance.channel,
        c.max_delta,
        c.tolerance.pixels
    )
}
