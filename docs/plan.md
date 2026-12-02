# X_eTaL-graphics -- Implementation Plan

Portable GPU graphics for X_eTaL (the eXperimental Extensible Typed
Array Language, `../X_eTaL`): a small Rust renderer on wgpu, driven by
X_eTaL programs through the extension infrastructure of
`../X_eTaL-extensions`, without changing the base language.

Development is driven by agentrail sagas (one active saga in
`.agentrail/`, finished or superseded sagas archived to
`.agentrail-archive/`). Each saga delivers one demonstrable milestone.
Every step is TDD (Red / Green / Refactor) and ends with the checks in
CLAUDE.md and a commit before `agentrail complete`.

Source: `docs/research.pdf` (text in `docs/research.txt`), an archival
design conversation. It is NOT normative: the decisions below govern
where it disagrees.

## Decisions

- **P1 One repository.** X_eTaL-graphics holds rendering, shaders,
  graphics assets and GPU visualization. No X_eTaL-metal,
  X_eTaL-vulkan or X_eTaL-webgpu repositories until a direct-API
  effort outgrows `experiments/`.
- **P2 wgpu is the one production renderer**, with WGSL shaders
  (validated by naga). Direct Vulkan (`ash`) and direct Metal
  (`objc2-metal`) live only in `experiments/` until a feature wgpu
  does not expose justifies them.
- **P3 Platforms and backends.**

  | Platform               | Primary backend      | Also tested                      | Developed on          |
  | ---------------------- | -------------------- | -------------------------------- | --------------------- |
  | macOS, Apple Silicon   | wgpu Metal           | wgpu Vulkan on KosmicKrisp; MoltenVK only as a comparison | super.local (M1 Ultra Mac Studio, macOS 27.2) |
  | Linux                  | wgpu Vulkan          | wgpu GL (fallback); Wayland and X11 | the Arch Linux machine |
  | Windows                | wgpu DX12 (inherited) | wgpu Vulkan                     | cross-built on Arch, run on a Windows machine |
  | Android                | wgpu Vulkan          | GLES fallback only if a device needs it | built on Arch, run on a device |
  | Browser                | wgpu WebGPU (Saga 4) | WebGL 2 stays with the existing Three.js demos | either |

  Out of scope: iPhone, iPad (iOS/iPadOS); Vulkan SC; Direct3D 11,
  Mantle, Glide, Stage3D, GNM, NVN. DXVK, MoltenVK and Dawn are
  external infrastructure we never integrate directly.
- **P4 KosmicKrisp.** On Apple Silicon with macOS 26 or later the
  Vulkan path is wgpu's Vulkan backend loading the KosmicKrisp ICD
  (Vulkan 1.4 over Metal 4, shipped in the Vulkan SDK). `xetal-gfx
  info` must name the Vulkan driver so a run on KosmicKrisp is never
  confused with one on MoltenVK. Metal stays the macOS default; the
  same scene on Metal and on Vulkan-over-Metal, same GPU, is a
  benchmark and a teaching demo.
- **P5 Backend selection.** `auto` (the platform's primary), or one
  of `metal`, `vulkan`, `dx12`, `gl`, `webgpu`, chosen by a `--backend`
  flag or `XETAL_GFX_BACKEND`. Asking for a backend the platform lacks
  is an error naming what is available, never a silent fallback.
- **P6 Hosts and portability.** macOS work is done on super.local;
  Linux, Windows and Android work on the Arch machine. Every step
  prompt names its host. All code compiles for every target:
  platform code is `cfg`-gated under `crates/graphics-native/src/platform/`,
  and `scripts/check-targets.sh` runs `cargo check` for the other
  targets (`aarch64-apple-darwin`, `x86_64-unknown-linux-gnu`,
  `x86_64-pc-windows-gnu`, `aarch64-linux-android`) where the host
  can, so a Mac step cannot quietly break Linux and the reverse.
- **P7 Testing.** Rendering is tested headlessly: render to an
  offscreen texture, read it back, compare with a committed PNG under
  a per-pixel tolerance (goldens per backend family when rasterization
  differs). CLI output is pinned with reg-rs (`reg/`), with
  host-specific lines (adapter name, driver version) filtered out.
  A test that needs a GPU and finds no adapter skips with a message;
  it never passes silently on CI-less hosts by doing nothing else.
- **P8 X_eTaL integration (Saga 2).** The graphics extension is an
  ABI V1 `cdylib` in the X_eTaL-extensions style with an `.xtl`
  facade: a fixed set of statically typed operations over scalars,
  arrays and tuples (graphics_open, graphics_capabilities,
  mesh_create, texture_create, material_create, instances_update,
  camera_update, lights_update, scene_render, graphics_metrics,
  resource_release -- working names). GPU resources are opaque ids
  checked for kind and generation. No graphics types, records or
  syntax are added to X_eTaL. X_eTaL and X_eTaL-extensions are used at
  pinned commits (`XETAL_COMMIT`, `EXTENSIONS_COMMIT`), as the sibling
  repositories do; missing features go in `docs/xetal-asks.md`.
- **P9 Simulation and rendering are separate.** The simulation ticks at
  its own rate; the renderer interpolates. Game state never depends on
  frame rate, shadow quality or particle count; identical replays give
  identical state checksums.
- **P10 Capability profiles.** G0 compatibility, G1 portable modern
  (the default target: Metal, Vulkan, DX12, WebGPU), G2 advanced
  desktop, G3 backend-specific experiments. Profiles are computed from
  the adapter's features and limits at run time, never from its name.
  The rules (`graphics_core::classify`): G1 needs compute, full WebGPU
  downlevel compliance and at least WebGPU's default limits (2D
  textures 8192, 4 bind groups, 8 storage buffers per stage, 128 MiB
  storage bindings, 256 MiB buffers, 256 workgroup invocations); G2
  adds indirect-first-instance, timestamp queries, 16384 textures and
  1 GiB storage bindings and buffers (GPU culling, indirect drawing,
  GPU timing); G3 adds ray queries or mesh shaders on top of G2. wgpu's
  Metal backend reports both experimental features on the M1 Ultra, so
  super.local classifies as G3; G3 work stays optional.
- **P11 Code shape.** One Cargo workspace, small crates under
  `crates/` (`graphics-core` without GPU dependencies, `graphics-wgpu`,
  `graphics-image` (images, comparison, goldens; no GPU),
  `graphics-math` (camera matrices, meshes; no GPU), `graphics-metrics`
  (frame timing, counters, JSON reports; no GPU), `graphics-scenes`
  (each scene's pipeline, buffers, shader),
  `graphics-native` with the `xetal-gfx` binary, later
  `graphics-extension`, `graphics-assets`, `graphics-web`,
  `graphics-bench`); sw-checklist limits as in `../X_eTaL`. Shaders in
  `shaders/wgsl/`. `just` is the entry point; recipes call `scripts/`.

## Saga 1 -- foundations  [ACTIVE]

Goal: a triangle and a rotating cube rendered by the same Rust code on
macOS (Metal, and Vulkan on KosmicKrisp), Linux (Vulkan), Windows
(DX12 and Vulkan) and Android (Vulkan), with adapter discovery,
offscreen golden tests and frame timing. No X_eTaL yet.

| #  | Step slug         | Host        | Delivers |
| -- | ----------------- | ----------- | -------- |
| 1  | scaffold          | either      | done: workspace, crates, `xetal-gfx --version`, justfile, gate, check-targets, README, CHANGES.md |
| 2  | adapter-probe     | super.local | done: `xetal-gfx info`: adapters, backend, driver, features, limits, G-profile; `--json`; reg-rs golden |
| 3  | offscreen-triangle | super.local | done: headless render, readback, PNG golden compare harness |
| 4  | window-triangle   | super.local | done: winit window, surface, resize, vsync, frame timing |
| 5  | cube-metrics      | super.local | done (the windowed run moved to step 6): depth, uniforms, rotating cube, frame metrics (p50/p99, draw calls) |
| 6  | kosmickrisp       | super.local | done (timings with Screen Sharing connected, about 120 fps for all): brew install, wgpu Vulkan on KosmicKrisp, driver identification, Metal vs Vulkan-over-Metal timing, MoltenVK comparison |
| 7  | linux-vulkan      | Arch        | moved to the deferred platforms saga (reserved here): Vulkan and GL on Linux, Wayland and X11, goldens, packages documented |
| 8  | windows           | Arch + Windows | moved to the deferred platforms saga (reserved here): cross build, DX12 and Vulkan runs, how-to |
| 9  | android           | Arch + device | moved to the deferred platforms saga (reserved here): NDK build, android-activity, Vulkan triangle and cube, surface lifecycle |
| 10 | foundations-retro | either      | docs/platforms.md matrix of verified results, README tour, retrospective; closes Saga 1 for macOS |

## Saga 1b -- platforms  [DEFERRED]

Saga 1's steps 7-9 need the Arch Linux machine (and a Windows machine
and an Android device), so they moved into a saga of their own, kept
in the repository under `sagas/platforms/` (plan.md and one prompt
file per step) until it is started there. agentrail keeps one active
saga at a time: archive the finished one, then `just start-saga
platforms` loads it. In Saga 1 the three steps stay reserved for it.

| #  | Step slug         | Host        | Delivers |
| -- | ----------------- | ----------- | -------- |
| 1  | linux-vulkan      | Arch        | Saga 1 step 7: Vulkan and GL on Linux, Wayland and X11, goldens, lavapipe recipe, packages documented |
| 2  | windows           | Arch + Windows | Saga 1 step 8: cross build, DX12 and Vulkan runs, how-to |
| 3  | android           | Arch + device | Saga 1 step 9: NDK build, android-activity, Vulkan triangle and cube, surface lifecycle |
| 4  | platforms-retro   | Arch        | the verified-results matrix for Linux, Windows and Android; README platform notes; gate on Arch; retrospective |

## Saga 2 -- X_eTaL bridge

Goal: an X_eTaL program draws the triangle and the cube. Pin X_eTaL
and X_eTaL-extensions; the `graphics` extension (ABI V1 cdylib +
`Graphics.xtl` facade) with the P8 operations; resource id validation;
demos `01-triangle` and `02-transformations` written in X_eTaL;
`docs/xetal-asks.md`.

## Saga 3 -- array instancing and the benchmark lab

Goal: the array language's advantage, measured. Demo `03-instancing`:
100 to 100,000 cubes from X_eTaL-generated transform arrays, one
instanced draw per mesh and material; incremental buffer updates;
`graphics-bench` with recorded environments (host, GPU, driver,
backend, resolution, vsync); a report comparing Metal and Vulkan on
KosmicKrisp on super.local, Vulkan on the Arch machine's NVIDIA GPU,
DX12 on Windows and Vulkan on Android.

## Saga 4 -- browser parity

Goal: the Saga 1-3 demos in the browser: Rust to WASM, WebGPU, Yew and
Trunk, published to GitHub Pages from a local build.

## Saga 5 -- realistic rendering

Goal: terrain from X_eTaL height fields (`06-terrain`), glTF import of
the Blender-generated evolving-game assets, PBR materials, textures,
dynamic shadows, the castle scene (`09-castle`).

## Saga 6 -- evolving-game integration

Goal: an optional wgpu renderer for evolving-game consuming its shared
scene description, beside the existing SVG and Three.js renderers;
simulation and rendering at separate rates (P9); replay checksums
identical across renderers; start with Castle Defense's Defend the
Bridge level.

## Saga 7 -- compute and scale

Goal: GPU particles (`07-particles`), compute-based culling, LOD,
indirect drawing where supported, skeletal animation (`08-animation`);
the massive army demo.

## Research track (independent of the sagas above)

- X_eTaL to WGSL shader generation (the diffuse-lighting example: the
  equation, the X_eTaL, the WGSL, the backend shader, the result).
- `experiments/vulkan-direct` (ash), `experiments/metal-direct`,
  `experiments/kosmickrisp`: only when a measured need appears.
- Slang as a portable shader target, complementary to Mojo.
- Not planned: ray tracing, mesh shaders, OpenXR, Vulkan SC, embedded
  Adreno (UNO Q) until the main track is done.
