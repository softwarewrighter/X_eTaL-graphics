//! Which Vulkan driver an adapter runs on, from the driver strings it
//! reports. On Apple Silicon both KosmicKrisp and MoltenVK put Vulkan
//! over Metal on the same GPU with the same adapter name, so only the
//! driver strings tell them apart.

use std::fmt;

/// A Vulkan driver this project knows by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Driver {
    /// Mesa's conformant Vulkan over Metal.
    KosmicKrisp,
    /// The Khronos portability layer, Vulkan over Metal.
    MoltenVk,
    /// Mesa's CPU rasterizer.
    Llvmpipe,
}

impl Driver {
    /// The driver named by `driver` or `driver_info` (case ignored),
    /// or None when neither names a known one.
    pub fn identify(driver: &str, driver_info: &str) -> Option<Driver> {
        let text = format!("{driver} {driver_info}").to_ascii_lowercase();
        [
            ("kosmickrisp", Driver::KosmicKrisp),
            ("moltenvk", Driver::MoltenVk),
            ("llvmpipe", Driver::Llvmpipe),
        ]
        .into_iter()
        .find(|(key, _)| text.contains(key))
        .map(|(_, d)| d)
    }

    /// What the driver is, in a few words.
    pub fn meaning(self) -> &'static str {
        match self {
            Driver::KosmicKrisp => "Mesa's Vulkan over Metal",
            Driver::MoltenVk => "Khronos' Vulkan portability layer over Metal",
            Driver::Llvmpipe => "Mesa's CPU rasterizer, no GPU",
        }
    }
}

impl fmt::Display for Driver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Driver::KosmicKrisp => "KosmicKrisp",
            Driver::MoltenVk => "MoltenVK",
            Driver::Llvmpipe => "llvmpipe",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_drivers_from_sample_strings() {
        let samples = [
            ("KosmicKrisp", "Mesa 26.3.1", Some(Driver::KosmicKrisp)),
            ("", "Mesa 26.3.1 (KosmicKrisp)", Some(Driver::KosmicKrisp)),
            ("MoltenVK", "1.4.2", Some(Driver::MoltenVk)),
            ("", "MoltenVK 1.2.11", Some(Driver::MoltenVk)),
            (
                "llvmpipe",
                "Mesa 26.3.1 (LLVM 23.1.6)",
                Some(Driver::Llvmpipe),
            ),
            ("NVIDIA", "580.95.05", None),
            ("radv", "Mesa 26.3.1", None),
            ("", "", None),
        ];
        for (driver, info, want) in samples {
            assert_eq!(Driver::identify(driver, info), want, "{driver:?} {info:?}");
        }
    }

    #[test]
    fn names_and_meanings() {
        assert_eq!(Driver::KosmicKrisp.to_string(), "KosmicKrisp");
        assert_eq!(Driver::MoltenVk.to_string(), "MoltenVK");
        assert!(Driver::KosmicKrisp.meaning().contains("Metal"));
    }
}
