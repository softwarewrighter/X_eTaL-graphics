# Platforms

What runs where: the hosts this repository is developed on, the
backends each platform offers, what has been verified on which
machine, and the tools installed to get there. A result is recorded
only after it was run on that machine.

## Hosts

| Host          | Machine                      | OS        | GPU                | Used for |
| ------------- | ---------------------------- | --------- | ------------------ | -------- |
| super.local   | Mac Studio, M1 Ultra, 64 GB  | macOS 26  | Apple M1 Ultra     | Metal; Vulkan via KosmicKrisp (and MoltenVK for comparison) |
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

| Date       | Host        | Platform | Backend | Driver | What | Result |
| ---------- | ----------- | -------- | ------- | ------ | ---- | ------ |
| 2026-11-28 | super.local | macos    | --      | --     | `cargo check` for aarch64-apple-darwin, x86_64-unknown-linux-gnu, x86_64-pc-windows-gnu, aarch64-linux-android | ok |
| 2026-11-28 | super.local | macos    | --      | --     | `xetal-gfx backends`, unit tests, reg-rs goldens | ok |

## Tools installed

| Date       | Host        | Tool | How | Why |
| ---------- | ----------- | ---- | --- | --- |
| 2026-11-28 | super.local | poppler (pdftotext) | `brew install poppler` | docs/research.txt from docs/research.pdf |
| 2026-11-28 | super.local | Rust targets x86_64-unknown-linux-gnu, x86_64-pc-windows-gnu, aarch64-linux-android | `rustup target add` (scripts/check-targets.sh) | checking the other platforms from this host |
