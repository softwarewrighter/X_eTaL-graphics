//! `xetal-gfx info`: the adapter report as text.

use std::fmt::Write;

use graphics_core::{AdapterReport, Driver, InfoReport, KeyLimits};

/// The report as indented text, one block per adapter.
pub fn info_text(report: &InfoReport) -> String {
    let mut out = format!(
        "platform: {}\nbackend: {} (requested {})\n",
        report.platform, report.backend, report.requested
    );
    for (i, a) in report.adapters.iter().enumerate() {
        adapter_text(&mut out, i, a);
    }
    out
}

fn adapter_text(out: &mut String, i: usize, a: &AdapterReport) {
    let caps = &a.capabilities;
    let features: Vec<&str> = caps.features.iter().map(|f| f.name()).collect();
    let _ = writeln!(out, "adapter {i}: {}", a.name);
    let _ = writeln!(out, "  backend: {}", a.backend);
    let _ = writeln!(out, "  device type: {}", a.device_type);
    let _ = writeln!(out, "  driver: {}", or_unreported(&a.driver));
    let _ = writeln!(out, "  driver info: {}", or_unreported(&a.driver_info));
    if let Some(d) = Driver::identify(&a.driver, &a.driver_info) {
        let _ = writeln!(out, "  identified driver: {d} ({})", d.meaning());
    }
    let _ = writeln!(
        out,
        "  vendor/device: {:#06x} / {:#06x}",
        a.vendor_id, a.device_id
    );
    let _ = writeln!(out, "  profile: {} ({})", a.profile, a.profile.meaning());
    let _ = writeln!(
        out,
        "  compute: {}, WebGPU compliant: {}",
        yes_no(caps.compute),
        yes_no(caps.webgpu_compliant)
    );
    let features = if features.is_empty() {
        "none".to_string()
    } else {
        features.join(", ")
    };
    let _ = writeln!(out, "  features: {features}");
    let _ = writeln!(out, "  limits: {}", limits_text(&caps.limits));
}

fn limits_text(l: &KeyLimits) -> String {
    format!(
        "texture 2d {}, bind groups {}, storage buffers/stage {}, storage binding {}, \
         buffer {}, workgroup invocations {}",
        l.max_texture_dimension_2d,
        l.max_bind_groups,
        l.max_storage_buffers_per_shader_stage,
        bytes(l.max_storage_buffer_binding_size),
        bytes(l.max_buffer_size),
        l.max_compute_invocations_per_workgroup
    )
}

/// Bytes in a whole binary unit (GiB or MiB) when exact, else the
/// exact count with an approximation in GiB or MiB.
fn bytes(n: u64) -> String {
    const GIB: u64 = 1 << 30;
    const MIB: u64 = 1 << 20;
    match n {
        n if n >= GIB && n % GIB == 0 => format!("{} GiB", n / GIB),
        n if n >= MIB && n % MIB == 0 => format!("{} MiB", n / MIB),
        n if n >= GIB => format!("{n} bytes ({:.2} GiB)", n as f64 / GIB as f64),
        n if n >= MIB => format!("{n} bytes ({:.2} MiB)", n as f64 / MIB as f64),
        n => format!("{n} bytes"),
    }
}

fn or_unreported(s: &str) -> &str {
    if s.is_empty() { "(not reported)" } else { s }
}

fn yes_no(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}
