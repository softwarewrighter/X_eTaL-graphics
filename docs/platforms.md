# Platforms

What runs where: the hosts this repository is developed on, the
backends each platform offers, what has been verified on which
machine, and the tools installed to get there. A result is recorded
only after it was run on that machine.

## Hosts

| Host          | Machine                      | OS        | GPU                | Used for |
| ------------- | ---------------------------- | --------- | ------------------ | -------- |
| super.local   | Mac Studio, M1 Ultra, 64 GB  | macOS 27.2 | Apple M1 Ultra    | Metal; Vulkan via KosmicKrisp (and MoltenVK for comparison) |
| Arch machine  | (to be recorded)             | Arch Linux | (to be recorded)  | Linux Vulkan and GL; Windows cross builds; Android builds |

## Backends by platform

`xetal-gfx backends --all` prints this from the code
(`graphics_core::Platform::backends`); the first is the primary, which
`auto` selects.

| Platform | Backends (primary first)  | Notes |
| -------- | ------------------------- | ----- |
| macos    | metal, vulkan             | vulkan is a Vulkan driver over Metal: KosmicKrisp (macOS 26+), MoltenVK as a comparison |
| linux    | vulkan, gl                |       |
| windows  | dx12, vulkan, gl          | DX12 comes with wgpu |
| android  | vulkan, gl                | gl is GLES, only if a device needs it |
| web      | webgpu                    | WebGL 2 stays with the existing Three.js pages |

## Verified results

`xetal-gfx info` (text) and `xetal-gfx info --json` (schema 1) give the
adapter details recorded here.

| Date       | Host        | Platform | Backend | Driver | What | Result |
| ---------- | ----------- | -------- | ------- | ------ | ---- | ------ |
| 2026-11-28 | super.local | macos    | --      | --     | `cargo check` for aarch64-apple-darwin, x86_64-unknown-linux-gnu, x86_64-pc-windows-gnu, aarch64-linux-android | ok |
| 2026-11-28 | super.local | macos    | --      | --     | `xetal-gfx backends`, unit tests, reg-rs goldens | ok |
| 2026-11-28 | super.local | macos    | metal (auto and explicit) | not reported by wgpu's Metal backend | `xetal-gfx info`: one adapter, Apple M1 Ultra, integrated, vendor/device 0x0000/0x0000, profile G3 (ray-query and mesh-shader reported as experimental), 2D textures 16384, 8 bind groups, 29 storage buffers/stage, 1024 workgroup invocations, about 4 GiB buffers | ok |
| 2026-11-28 | super.local | macos    | metal   | --     | offscreen triangle (256x256) against its golden; `xetal-gfx render triangle` | ok |
| 2026-11-28 | super.local | macos    | metal   | --     | `xetal-gfx demo triangle` with the screen locked (remote session): the surface reports occluded on every frame; the demo pauses drawing, says so, and quits on `--seconds` | ok (hidden-window path) |
| 2026-11-28 | super.local | macos    | metal   | --     | `xetal-gfx demo triangle` visible, vsync on and off | not run yet: the screen was locked |
| 2026-11-28 | super.local | macos    | vulkan  | --     | `xetal-gfx --backend vulkan info`: no Vulkan driver installed yet (KosmicKrisp is step 6) | no adapter, exit 3, as expected |

## Golden images by backend family

One shared golden per scene (`tests/golden/NAME.png`), blessed on
Metal (super.local, 2026-11-28). The triangle test allows a channel
difference of 8 and 0.5% of pixels differing, enough for edge
rasterization differences between backends. A backend whose renders
still differ gets its own `NAME.BACKEND.png`; none needed so far.
Each override is listed here with the reason.

| Golden | Blessed on | Backend-specific overrides |
| ------ | ---------- | -------------------------- |
| triangle.png | super.local, metal | none yet (to check: vulkan on KosmicKrisp, vulkan and gl on Linux, dx12 on Windows, vulkan on Android) |

## Tools installed

| Date       | Host        | Tool | How | Why |
| ---------- | ----------- | ---- | --- | --- |
| 2026-11-28 | super.local | poppler (pdftotext) | `brew install poppler` | docs/research.txt from docs/research.pdf |
| 2026-11-28 | super.local | Rust targets x86_64-unknown-linux-gnu, x86_64-pc-windows-gnu, aarch64-linux-android | `rustup target add` (scripts/check-targets.sh) | checking the other platforms from this host |
