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
| 2026-11-28 | super.local | macos    | metal   | --     | `xetal-gfx demo triangle` (release), 960x720 Bgra8UnormSrgb on the 1920x1080 60 Hz display, vsync on, 5 s: 61.3 fps, mean 16.32 ms, p50 16.64 ms, p99 17.57 ms, 1% low 55.1 fps (steady seconds: 60.0 fps) | ok |
| 2026-11-28 | super.local | macos    | metal   | --     | the same, vsync off, 5 s: 439.1 fps, mean 2.28 ms, p50 1.44 ms, p99 7.31 ms, 1% low 72.4 fps (the first second includes start-up) | ok |
| 2026-11-28 | super.local | macos    | metal   | --     | `--capture`: the presented frame saved as images/demo-triangle-metal.png; same colors as the offscreen golden (sRGB surface, BGRA swapped) | ok |
| 2026-11-28 | super.local | macos    | metal   | --     | resize, minimize and Escape by hand | not run: nobody at the screen (the hidden-window path was exercised by the lock screen and window start-up) |
| 2026-11-28 | super.local | macos    | metal   | --     | offscreen cube (depth, uniforms, Lambert) against cube-30.png; `render cube --angle` | ok |
| 2026-11-28 | super.local | macos    | metal   | --     | `demo cube --json-metrics` with the screen locked: no frames, no JSON, exit 2 | ok (error path) |
| 2026-11-28 | super.local | macos    | metal   | --     | `demo cube` visible, vsync on and off, `--json-metrics`, `--capture` | not run yet: the screen was locked; moved into step 6 (kosmickrisp), which runs windows on super.local |
| 2026-11-28 | super.local | macos    | vulkan  | --     | `xetal-gfx --backend vulkan info`: no Vulkan driver installed yet (KosmicKrisp is step 6) | no adapter, exit 3, as expected |
| 2026-11-29 | super.local | macos    | vulkan  | KosmicKrisp (Mesa 26.3.1), llvmpipe, MoltenVK 1.4.2 | `xetal-gfx --backend vulkan info` with no variables set: three adapters; KosmicKrisp: Apple M1 Ultra, integrated, 0x106b/0x0064, G2; MoltenVK: Apple M1 Ultra, integrated, 0x106b/0x1b020207, G2; llvmpipe: cpu, G1. Each identified by `identified driver:` | ok |
| 2026-11-29 | super.local | macos    | vulkan  | KosmicKrisp, MoltenVK | `VK_DRIVER_FILES` selects one driver: `info` then lists one adapter | ok |
| 2026-11-29 | super.local | macos    | vulkan  | KosmicKrisp, MoltenVK | offscreen triangle and cube-30 (`just goldens-kk`, `just goldens-mvk`): pass the shared goldens; the renders are byte-identical to Metal's | ok |
| 2026-11-29 | super.local | macos    | vulkan  | KosmicKrisp, MoltenVK | `demo cube` window with the screen locked: the window, the Vulkan surface (960x720 Bgra8UnormSrgb) and `--capture` work, the captured frames look right; but unlike Metal, the Vulkan surface never reports occluded on a locked screen and does not wait for vsync there (about 1700 fps with vsync on), so locked-screen timings are not comparable | ok (window path); timings not recorded |
| 2026-11-29 | super.local | macos    | metal, vulkan | -- | `demo --capture` had stopped saving since step 5 (the first frame took the path before any image existed); fixed, with a unit test | fixed |
| 2026-12-01 | super.local | macos    | metal   | --     | `demo cube` (release), unlocked, 960x720 Bgra8UnormSrgb, vsync on, 6 s, `--json-metrics`, `--capture images/demo-cube-metal.png`: 62.8 fps, mean 15.92 ms, p50 16.66 ms, p99 17.62 ms, 1% low 51.7 fps; 1 draw and 128 bytes uploaded per frame; the capture looks right | ok |
| 2026-12-01 | super.local | macos    | metal, vulkan | KosmicKrisp, MoltenVK | triangle and cube windowed, vsync off, 10 s each, with a Screen Sharing session connected: every run about 120 fps (mean 7.97 to 8.38 ms, p99 17.2 to 17.5 ms), twice the 60 Hz refresh, where Metal alone drew about 440 fps unshared (step 4). The shared session, not the renderer, sets the pace; accepted as the step 6 record (see Metal vs Vulkan over Metal below) | ok (runs) |

## Verified results matrix

Each cell: verified (with the date), failed, or not run. "Offscreen"
is the scene rendered without a window and compared with its golden;
"window" is the demo in a window, vsync on and off. Details and
numbers are in the table above. Linux, Windows and Android are the
deferred platforms saga (sagas/platforms), run on the Arch machine.

| Platform | Backend | Driver | Host | GPU | info | Offscreen triangle | Offscreen cube | Window triangle | Window cube |
| -------- | ------- | ------ | ---- | --- | ---- | ------------------ | -------------- | --------------- | ----------- |
| macos | metal | (not reported) | super.local | Apple M1 Ultra | verified 2026-11-28 | verified 2026-11-28 | verified 2026-11-28 | verified 2026-11-28 | verified 2026-12-01 |
| macos | vulkan | KosmicKrisp (Mesa 26.3.1) | super.local | Apple M1 Ultra | verified 2026-11-29 | verified 2026-11-29 | verified 2026-11-29 | verified 2026-12-01 | verified 2026-12-01 |
| macos | vulkan | MoltenVK 1.4.2 | super.local | Apple M1 Ultra | verified 2026-11-29 | verified 2026-11-29 | verified 2026-11-29 | verified 2026-12-01 | verified 2026-12-01 |
| macos | vulkan | llvmpipe (Mesa 26.3.1) | super.local | CPU | verified 2026-11-29 (listed) | not run | not run | not run | not run |
| linux | vulkan | | Arch machine | | not run | not run | not run | not run | not run |
| linux | gl | | Arch machine | | not run | not run | not run | not run | not run |
| windows | dx12 | | Windows machine | | not run | not run | not run | not run | not run |
| windows | vulkan | | Windows machine | | not run | not run | not run | not run | not run |
| android | vulkan | | Android device | | not run | not run | not run | not run | not run |
| web | webgpu | | | | not run (Saga 4) | not run | not run | not run | not run |

Not verified anywhere yet: resize, minimize and Escape by hand on
macOS (the hidden-window path was exercised by the lock screen);
Metal vs Vulkan timings without Screen Sharing.

## Golden images by backend family

One shared golden per scene (`tests/golden/NAME.png`), blessed on
Metal (super.local, 2026-11-28). The triangle test allows a channel
difference of 8 and 0.5% of pixels differing, enough for edge
rasterization differences between backends. A backend whose renders
still differ gets its own `NAME.BACKEND.png`; none needed so far.
Each override is listed here with the reason.

| Golden | Blessed on | Backend-specific overrides |
| ------ | ---------- | -------------------------- |
| cube-30.png | super.local, metal | none (same list as the triangle) |
| triangle.png | super.local, metal | none; vulkan on KosmicKrisp and on MoltenVK match it exactly (2026-11-29). To check: vulkan and gl on Linux, dx12 on Windows, vulkan on Android |

## Tools installed

| Date       | Host        | Tool | How | Why |
| ---------- | ----------- | ---- | --- | --- |
| 2026-11-28 | super.local | poppler (pdftotext) | `brew install poppler` | docs/research.txt from docs/research.pdf |
| 2026-11-28 | super.local | Screen Sharing (partly) | `sudo launchctl enable` and `bootstrap` of com.apple.screensharing over ssh: port 5900 listens, but connections are refused until Screen Sharing is turned on in System Settings, General, Sharing at the machine | seeing windows on super.local from another room (instead, `demo --capture` saves what the window shows) |
| 2026-11-28 | super.local | Rust targets x86_64-unknown-linux-gnu, x86_64-pc-windows-gnu, aarch64-linux-android | `rustup target add` (scripts/check-targets.sh) | checking the other platforms from this host |
| 2026-11-29 | super.local | vulkan-loader 1.4.363.0, vulkan-tools 1.4.363.0 (vulkaninfo), molten-vk 1.4.2, mesa 26.3.1 (KosmicKrisp and llvmpipe Vulkan drivers; Homebrew builds KosmicKrisp on macOS 26 and later) | `brew install vulkan-loader vulkan-tools molten-vk mesa` | Vulkan on Apple Silicon: the loader, KosmicKrisp, and MoltenVK for comparison. No LunarG SDK needed |

## Vulkan on macOS

wgpu enumerates Vulkan drivers on macOS only with its
`vulkan-portability` feature (graphics-wgpu turns it on for macOS):
both KosmicKrisp and MoltenVK are portability drivers.

wgpu opens the loader by its bare name, `libvulkan.dylib`, and dyld
looks for bare names only in /usr/lib and in
`DYLD_FALLBACK_LIBRARY_PATH`, which it reads when a process starts.
Homebrew installs the loader in /opt/homebrew/lib (the LunarG SDK in
$VULKAN_SDK/lib). So when Vulkan is selected and the loader is in
neither place dyld looks, xetal-gfx starts itself again, once, with
that directory added to `DYLD_FALLBACK_LIBRARY_PATH`
(graphics-native `platform/macos.rs`). Loading the library by its
full path first does not help: dyld does not match a bare name to an
already loaded library. Test binaries cannot restart themselves, so
`scripts/goldens-vulkan.sh` sets the path for them.

With both drivers installed the loader lists both, and llvmpipe (a
CPU driver) too. `VK_DRIVER_FILES` names the one driver manifest to
load: `just demo-kk NAME` and `just goldens-kk` use KosmicKrisp's
(/opt/homebrew/share/vulkan/icd.d/kosmickrisp_mesa_icd.aarch64.json),
`just demo-mvk NAME` and `just goldens-mvk` MoltenVK's
(/opt/homebrew/etc/vulkan/icd.d/MoltenVK_icd.json). `xetal-gfx info`
and the demo's banner and JSON report name the driver: both report
the same adapter name, Apple M1 Ultra.

## Metal vs Vulkan over Metal

A first comparison on super.local (M1 Ultra, macOS 27.2.1), 2026-12-01:
release build, windows of 960x720 Bgra8UnormSrgb, vsync off, 10 s per
run, one run each, with a Screen Sharing session connected.

| Scene | Backend | Driver | fps | mean ms | p50 ms | p99 ms | 1% low fps | Frames |
| ----- | ------- | ------ | --- | ------- | ------ | ------ | ---------- | ------ |
| triangle | metal  | (not reported) | 125.5 | 7.97 | 0.30 | 17.25 | 57.6 | 1241 |
| triangle | vulkan | KosmicKrisp    | 119.4 | 8.37 | 3.79 | 17.46 | 42.8 | 1193 |
| triangle | vulkan | MoltenVK       | 119.5 | 8.37 | 8.87 | 17.22 | 47.4 | 1193 |
| cube     | metal  | (not reported) | 119.9 | 8.34 | 7.15 | 17.29 | 50.3 | 1185 |
| cube     | vulkan | KosmicKrisp    | 119.4 | 8.38 | 10.24 | 17.41 | 47.5 | 1192 |
| cube     | vulkan | MoltenVK       | 119.6 | 8.36 | 6.18 | 17.39 | 47.8 | 1195 |

Caveats: the shared screen paces presentation at about twice the 60
Hz refresh for every backend, so these numbers say that all three
keep up with it, not which renderer is faster (unshared, Metal alone
drew about 440 fps in step 4). One run each; the medians vary with
how frames line up against that pacing. The renderers' own cost
needs a run without Screen Sharing (`just compare-macos`, at the
machine) or GPU timestamp queries, both left for later.
