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
  platform code is `cfg`-gated in `crates/graphics-platform/`,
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
  (each scene's pipeline, buffers, shader), `graphics-demo` (window
  demos and per-platform code), `graphics-native` with the
  `xetal-gfx` binary, later
  `graphics-extension`, `graphics-assets`, `graphics-web`,
  `graphics-bench`); sw-checklist limits as in `../X_eTaL`. Shaders in
  `shaders/wgsl/`. `just` is the entry point; recipes call `scripts/`.

- **P12 The window host (2026-12-02, the user's decision).** X_eTaL
  programs open GPU windows through a host binary built in this
  repository from X_eTaL-extensions' xetal-ext-bridge,
  xetal-ext-loader and xetal-ext-ui at EXTENSIONS_COMMIT, with
  `graphics` linked in statically, the way xetal-x links canvas and
  scene (xetal-x has no hook for another repository's window-owning
  extension; docs/xetal-asks.md question 1). It keeps xetal-ext-ui's
  main-thread model, so canvas, scene and audio can be linked into the
  same host. Asks G1 (is such a host supported, and what is its API)
  and G3 (drawing at the display's rate) are drafted for the
  extensions' owners; G2 (a hook so plain xetal-x could link
  `graphics`) is for later.

## Saga 1 -- foundations  [DONE for macOS, 2026-12-01]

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
| 10 | foundations-retro | either      | done: docs/platforms.md verified-results matrix, README tour with real output, this retrospective, the Saga 2 steps below |

### Saga 1 retrospective

What worked:

- One wgpu code base drew the same pixels on three drivers: the
  triangle and the cube rendered offscreen on Metal, on Vulkan through
  KosmicKrisp and on Vulkan through MoltenVK are byte-identical, so one
  golden per scene serves the whole macOS family (P7 held without
  overrides).
- Errors as values and no fallback (P5): asking for a backend the
  platform lacks, or one with no adapter, says so with an exit code;
  reg-rs pins those messages.
- Profiles from features and limits (P10) separated the drivers
  without naming them: Metal earns G3 (wgpu exposes ray queries and
  mesh shaders there), KosmicKrisp and MoltenVK G2, llvmpipe G1.
- `--capture` (the presented frame saved as a PNG) made windows
  checkable from another room, and the README's pictures come from it.

Metal vs KosmicKrisp:

- Homebrew's `mesa` ships KosmicKrisp (macOS 26 and later); no LunarG
  SDK was needed. wgpu needs its `vulkan-portability` feature to see
  either Vulkan-over-Metal driver, and xetal-gfx has to find the
  Vulkan loader itself (dyld does not search /opt/homebrew/lib for a
  bare library name; xetal-gfx restarts once with the path set).
- Both Vulkan drivers report the adapter as "Apple M1 Ultra": only the
  driver strings tell them apart (graphics-core `Driver`).
- Timings: with a Screen Sharing session connected every backend sat at
  about 120 fps, so the first comparison says that all three keep up,
  not which is faster. A renderer comparison needs an unshared run
  (`just compare-macos`) or GPU timestamp queries.

Surprises:

- A locked screen: Metal's surface reports occluded on every frame
  (the demo pauses and says so), while the Vulkan drivers keep drawing
  and stop honoring vsync (about 1,700 fps with vsync on).
- `demo --capture` silently saved nothing for a step after a refactor
  (the path was taken on the first frame); found only by running it on
  a new backend. Now unit-tested.
- Screen Sharing cannot be turned on over ssh on macOS 27 (it needs the
  System Settings switch at the machine), and `screencapture` needs a
  Screen Recording grant; in-app capture avoided both.
- agentrail keeps one saga active, so platform steps that need another
  machine moved to their own saga (Saga 1b) with a lane prefix.

What Saga 2 needs from X_eTaL-extensions (read at ecf574e: abi-v1.md,
bridge.md, ffi-macro.md, xetal-x's ext.rs, xetal-ext-ui), as questions
to settle in `docs/xetal-asks.md` before building:

1. Windows: xetal-x opens windows only for extensions compiled into it
   (`HOST_LINKED`: canvas and scene), because a window must live on the
   main thread. A wgpu `graphics` package built in this repository
   cannot be host-linked without changing xetal-x. Will
   X_eTaL-extensions accept a host-linked extension from another
   repository (a crate dependency behind a feature, or a registration
   hook), or should this repository build its own host binary from
   `xetal-ext-bridge` and `xetal-ext-ui`, as xetal-x does?
2. The event loop: xetal-ext-ui owns the one winit event loop
   (`serve` on the main thread, `on_main` for jobs). Can a wgpu
   surface be created inside an `on_main` job and driven at the
   display's rate (continuous redraw, vsync), or does the UI host
   assume event-paced drawing (canvas waits at most a frame)?
3. Resource ids: ABI V1 has no handles (tag 7 is reserved and
   rejected); audio uses Int ids by convention. P8's ids checked for
   kind and generation would be Ints encoding both. Is that the
   intended pattern, or is a handle tag planned?
4. Bandwidth: the `ext:` text channel moves about 2.6 million Floats a
   second (bridge.md), so 10,000 instances of 4 Floats each would cost
   about 15 ms a frame in transfer alone. The typed path
   (`xetal-ext-values`, about 80 times faster) needs E1 (a native hook
   in X_eTaL, plan Saga 23) or a host that runs the evaluator itself.
   Which does Saga 3 (instancing) plan on, and when is E1 expected?
5. Pinning: what EXTENSIONS_COMMIT should pair with which
   XETAL_COMMIT (extensions pins X_eTaL bcdd353 today), and does
   E14's notice of evaluator type changes apply to a graphics host?
6. scene and canvas draw on the CPU (softbuffer, M7: wgpu "waits until
   a scene outgrows the CPU"). Should `graphics` be that wgpu path
   for scene, a separate package, or eventually replace it?

## Saga 1b -- platforms  [DONE for Linux, 2026-12-01; Windows runs and Android deferred]

Saga 1's steps 7-9 need the Arch Linux machine (and a Windows machine
and an Android device), so they moved into a saga of their own, kept
in the repository under `sagas/platforms/` (plan.md and one prompt
file per step) until it is started there. agentrail keeps one active
saga at a time: archive the finished one, then `just start-saga
platforms` loads it. In Saga 1 the three steps stay reserved for it.

| #  | Step slug         | Host        | Delivers |
| -- | ----------------- | ----------- | -------- |
| 1  | linux-vulkan      | Arch        | done 2026-12-01 (large12, RTX 5060 Ti): Saga 1 step 7: Vulkan and GL on Linux, Wayland and X11, goldens, lavapipe recipe, packages documented |
| 2  | windows           | Arch + Windows | done in part 2026-12-01: the CLI cross-built and packaged on Arch (`just build-windows`, MinGW, a ZIP) with a Windows checklist (docs/windows.md); DX12 and Vulkan runs deferred (no Windows GPU desktop) |
| 3  | android           | Arch + device | deferred 2026-12-01 (reserved in the archived saga as deferred-android) |
| 4  | platforms-retro   | super.local (the user's choice; the Arch agent had finished its steps) | the matrix with Windows and Android marked deferred, goldens on Linux, README build notes, this retrospective |

### Saga 1b retrospective

- Linux was the easy platform: Vulkan and GL on NVIDIA, X11 and
  Wayland, and the CPU rasterizer (lavapipe) all passed against the
  goldens blessed on Metal, with no backend-specific golden. One
  shared golden per scene with a small tolerance has held across
  Metal, Vulkan over Metal (two drivers), NVIDIA and lavapipe.
- The surprise was the gate, not the GPU: sw-checklist (installed on
  Arch only) flagged module sizes and the CLI help, cleaned up on
  super.local (graphics-demo split out). Install it on super.local
  so both hosts run the same gate.
- Windows builds from Arch with the GNU target and no MSVC SDK; it
  has not run on Windows. Android was not attempted.
- Running two machines' agents on one repository worked through lane
  prefixes and PRs; the friction was the single active saga, which
  is why this retro was written on super.local.
- For later sagas: every new tier should be checked on the Arch
  machine (Vulkan, GL, lavapipe) as the macOS work lands, since it is
  cheap there; Windows and Android come back as their own saga when
  hardware is at hand, starting from docs/windows.md and step 3's
  prompt (in the archive).

## Saga 2 -- X_eTaL bridge  [DONE 2026-12-04 on super.local, Metal]

Goal: an X_eTaL program draws the triangle and the cube. Pin X_eTaL
and X_eTaL-extensions; the `graphics` extension (ABI V1 + `Graphics.xtl`
facade written with `Ffi.xtlm`) with the P8 operations; resource id
validation; demos `01-triangle` and `02-transformations` written in
X_eTaL; `docs/xetal-asks.md`.

Ordering: Saga 1b is archived (2026-12-01). Saga 2b's camera and
textures steps were started first, on the user's request (they need
no X_eTaL); Saga 2 follows. Saga 2 does not need Linux, Windows or
Android results.

| #  | Step slug        | Host        | Delivers |
| -- | ---------------- | ----------- | -------- |
| 1  | pin-and-asks     | super.local | XETAL_COMMIT and EXTENSIONS_COMMIT files and a check that builds against them; docs/xetal-asks.md with the six questions above, answered or filed upstream; the host decision (question 1) recorded as a P-decision |
| 2  | resource-ids     | either      | done 2026-12-02: a new crate, graphics-ids (graphics-core had 7 modules): ids pack kind (bits 40-47), generation (24-39) and slot (0-23) into a positive Int below 2^48; `Registry` checks kind, shape and generation on every use; released, stale, wrong-kind, made-up and full are errors with messages, never panics; unit tests, no GPU |
| 3  | graphics-ops     | super.local | done 2026-12-02: a new crate, graphics-ops: `Graphics::open(backend)`, `capabilities`, `metrics`, `release`; `target_create` (offscreen; windows are step 6), `flat_create` (x y r g b), `mesh_create` (12 Floats a vertex, Int indices), `grid_create` (cell codes and light 0-1), `sprites_create`/`sprites_set` (x z kind), `camera_create`/`camera_orbit`/`camera_first_person`/`camera_fog` (P8's camera_update split by view), `scene_render(target, camera, items)`, `target_read`; arrays checked in `graphics_ops::arrays` with messages; the triangle, cube-30, maze-start and maze-sprites through the API match their goldens on Metal, KosmicKrisp and MoltenVK |
| 4  | extension-abi    | super.local | done 2026-12-02: `extension/` (extension.toml; rust/ a workspace of its own on the pinned SDK in work/, excluded with work/ from the root workspace): 16 functions over graphics-ops (open, capabilities, metrics, release, target, flat, mesh, grid, sprites, sprites_set, camera, orbit, eye, fog, render, save), ABI arity at most 2 so a function takes an id or a pair on the left and an array on the right (scene's style); one open graphics behind a mutex; the program's mistakes InvalidArgument, the GPU's ExtensionFailure. Loaded by xetal-ext-loader as a shared library and statically, the triangle drawn through it matches its golden; `just extension` in the gate |
| 5  | facade           | super.local | done 2026-12-02: extension/lib/Graphics.xtl, one Ffi.xtlm line a native function (16), each with a doc comment, imported as `"gx:" u_se< "Graphics"`; ids go as the `int` kind (sent whole; a printed Float would round an id near 2^48); `sprites_set` is `gx:p_lace!`. reg-rs `graphics-types` pins `xetal-x type` of the facade (xetal-x built from the pins by `just xetal-x`); a test checks the facade binds every native function once. Ask G8 (a cargo 1.100 warning in the pinned workspace) |
| 6  | host-window      | super.local | done 2026-12-03: `xetal-xg` (host/, its own workspace on the pins) is xetal-x's main with `graphics` linked in (P12). `gx:w_indow!` opens a window on the main thread (xetal-ext-ui `on_main`), makes its wgpu surface there, and hands it to the program's thread, which draws into the window's offscreen target as before and copies it onto the surface (a Blit pass, shaders/wgsl/blit.wgsl) and presents (vsync). Pacing (question 2): `gx:n_ext!` returns `frame` on a steady cadence at the monitor's refresh rate, and presenting waits for vsync on the program's thread, never the main thread; about 62 fps at the display's 60 Hz (240 frames timed), Screen Sharing connected. Events and controls as in scene (`key`, `click`, `resize`, `close`; drag and held keys); XETAL_HEADLESS / XETAL_EVENTS / XETAL_FRAMES as in scene. reg-rs: host-window-events, host-window-frames, host-ext-list. Keys and mouse by hand: not yet tried (nobody at the screen) |
| 7  | demo-triangle    | super.local | done 2026-12-03: `demos/01-triangle.xtl` draws the triangle offscreen (256x256, saved as work/demos/01-triangle.png) and then in a window, a frame each `frame` event, until close, q or Escape, printing the backend and the frames drawn. host/tests/demos.rs runs it headless through xetal-xg and compares the saved picture and both window frames with the triangle golden (Rust's tolerance); reg-rs demo-01-triangle pins its output. On screen (Metal): 180 steps in 3.18 s with startup, the display's 60 Hz |
| 8  | demo-transforms  | super.local | done 2026-12-03: `demos/02-transformations.xtl` builds the cube in X_eTaL (24 vertices of 12 Floats from each face's normal, up and side by outer products, 36 indices), sends it once (`gx:m_esh!`), draws it offscreen at 30 degrees (saved as work/demos/02-transformations.png), then in a window turns it 1.5 degrees a frame: the angle computed in X_eTaL and sent as a camera update (`gx:o_rbit!`), each frame's draw calls and bytes uploaded read back (`gx:m_etrics`) and summed; it prints the frames and the averages (1 draw call, 192 bytes a frame). host/tests/demos.rs compares the saved picture and the first window frame with cube-30, and checks that the second turned; reg-rs demo-02-transformations. On screen (Metal): 180 steps in 3.14 s with startup, the display's 60 Hz |
| 8b | demo-maze        | super.local | done 2026-12-03 (agentrail step 9): `demos/04-maze.xtl` reads levels/maze.map itself (`[]N_GET`) and works out, as arrays, the cell codes (`i_ndexOf` into "#SPT"), the cell light (dark cells 89/255), the sprites (x z kind, row by row) and the start (cell middle, eye height 1.6, yaw from the arrow); one `gx:g_rid!` and one `gx:s_prites!` call send the level. Offscreen views from the start and among the sprites (320x180) match maze-start and maze-sprites. In a window (960x540) each frame turns the view by the drag (0.12 degrees a pixel, pitch limited to 89) and walks by the keys (w a s d or the arrows, 4 m/s at 60 frames a second, diagonals no faster), x then z, each axis stopping at the last step that keeps a 0.3 m body off the walls (the Rust walk slides flush to the wall; this stops up to a step short), then one `gx:e_ye!` call. host/tests/demos.rs checks the goldens and a short walk; reg-rs demo-04-maze walks east into a wall, turns by dragging and walks south into another (302 frames, release). On screen (Metal): 180 steps in 3.15 s with startup, the display's 60 Hz |
| 9  | bridge-cost      | super.local | done 2026-12-03 (agentrail step 10): docs/bridge-cost.md, `just bridge-cost`: demos/bridge-cost.xtl through xetal-xg, timed with X_eTaL-extensions' clock (built in the pinned clone, scripts/clock.sh; xetal-xg now also looks for libraries in work/extensions/target/release, reg-rs host-ext-clock), beside graphics-ops' ops_cost example making the same calls from Rust. Metal: about 104,000 calls a second (0.0096 ms the smallest, 0.017 ms a camera update), a draw 0.12 ms either way, a maze frame about 0.1 ms; 10,000 sprites (30,000 Floats) 5.4 ms from X_eTaL against 1.3 ms from Rust, so the text costs about 4.1 ms (7.3 million Floats a second); computing them in X_eTaL 1.3 ms. Input to Saga 3: few calls a frame, arrays in; 10,000 x 4 Floats a frame would cost about 7 ms of 16.7 until E1. Found: `gx:p_lace!` rebuilds the sprites' pipeline and art (about 0.7 ms fixed, in graphics itself), to fix first in Saga 3 |
| 10 | bridge-retro     | either      | done 2026-12-04 (agentrail step 11): this retrospective; Saga 3's steps proposed below (sagas/instancing/) for review |

### Saga 2 retrospective (2026-12-04)

What worked:

- An X_eTaL program draws the triangle, the cube and the maze, through
  X_eTaL-extensions' ABI V1 and a facade of Ffi.xtlm lines, at the
  pinned commits, with no change to X_eTaL or X_eTaL-extensions: every
  need went into docs/xetal-asks.md (G1 to G8, drafts, none filed).
- The layers held: graphics-ops is the operations as a Rust API with
  its own goldens; the extension is a thin shell over it; the facade
  is one line a function. A picture drawn from X_eTaL is held to the
  same golden as the one drawn from Rust, so each layer was checked
  against the one below it.
- The window host (P12, xetal-xg) kept xetal-x's behavior and added
  only the graphics package: windows on the main thread, drawing and
  vsync on the program's thread, frames at the display's 60 Hz.
- Headless runs with scripted events (XETAL_HEADLESS, XETAL_EVENTS,
  XETAL_FRAMES, as scene does) made every demo testable without a
  screen: cargo tests compare frames with goldens, reg-rs pins the
  output of a 302-frame walk.
- Saga 2b's shapes were the right ones: the maze is one grid call, one
  sprites call and one camera call a frame, and its calls cost well
  under 1% of a frame.

What the bridge costs (docs/bridge-cost.md):

- About 104,000 calls a second; a draw costs the same from X_eTaL as
  from Rust; Floats cross as text at about 7.3 million a second (nearly 3
  times the figure bridge.md gave). Per-object calls do not scale;
  arrays in few calls do, up to about 10,000 moving instances a frame
  at 60 Hz, until the typed path (E1, ask G4).

Surprises:

- Writing X_eTaL took more tries than the Rust beneath it: Int and
  Float do not mix (f_loat), strands are literals only, two-argument
  user functions are called infix, operator lambdas quote their
  function, e_ach wants scalars, t_ranspose is dyadic, there is no
  s_um. Each was found by running, not by reading; the demos' comments
  now show the working forms.
- `gx:p_lace!` (graphics-ops `sprites_set`) rebuilds the sprites'
  pipeline and art, about 0.7 ms even for one sprite: a cost in
  graphics, not the bridge, found only by measuring from both sides.
- Headless runs are still paced by `gx:n_ext!` (a tick at 60 Hz), so
  a long scripted walk takes seconds; in a debug build the maze test
  took 71 s, so the long walk moved to reg-rs (release) and the cargo
  test walks four frames.
- The clock extension had to be built inside the pinned clone
  (scripts/clock.sh) and found there (xetal-xg's search); the pins
  stayed unedited.

Not done:

- Keys and mouse by hand in an xetal-xg window: nobody was at the
  screen. The same events, scripted, reach the programs.
- The X_eTaL demos ran on Metal only: not on KosmicKrisp or MoltenVK
  through xetal-xg, not on the Arch machine, not on the live page.
- No ask was filed upstream (the user's decision).

What Saga 3 starts from: rewrite instance buffers in place (sprites
first, the 0.7 ms), instance arrays sent once and changed in part,
and the benchmark measuring from X_eTaL and from Rust side by side,
as bridge-cost did.

## The rendering roadmap  [PROPOSED 2026-12-01: for review]

The goal (the user's, 2026-12-01): a library with which X_eTaL games
get better in-game graphics, toward what first-person games have
shown, era by era: Wolfenstein 3D and Doom, Quake, Return to Castle
Wolfenstein and today's shooters, Red Dead Redemption's open world.
The eras give the order. Each tier adds a few techniques and ends in
a demo one can walk through, built with original levels, textures and
names (the games are a measure of technique, not material to copy).

The library offers these as few, large calls (meshes, materials,
lights, arrays of instances, a camera, a frame), not as GPU calls:
every call crosses the X_eTaL bridge, whose cost Saga 2 measures. An
array language's strength is the array: a map, a height field, ten
thousand transforms, sent as one call.

| Tier | Like | Techniques | Saga |
| ---- | ---- | ---------- | ---- |
| 0 | (all) | first-person camera (mouse look, WASD; game state outside the renderer, P9), depth buffer, textures with samplers and mipmaps, glTF meshes | 2b |
| 1 | Wolfenstein 3D, Doom | a level from an X_eTaL grid array (textured walls, floors, ceilings), billboard sprites, light fading with distance, sector brightness, nearest sampling for pixel art | 2b |
| 2 | (scale) | instanced drawing from X_eTaL transform arrays, incremental updates, the benchmark lab | 3 |
| 3 | Quake | full 3-D rooms from glTF, skybox, fog, many moving point lights by clustered forward shading (suits Apple's tile-based GPUs better than a fat G-buffer), optional baked lightmaps, particles | 5 |
| 4 | Return to Castle Wolfenstein to modern shooters | PBR materials (glTF metal/roughness), normal maps, shadow maps (cascades for the sun, cube maps for point lights), HDR with tonemapping, bloom and exposure, image-based lighting, SSAO, MSAA (cheap on Apple GPUs) then TAA, skeletal animation, decals; the castle scene | 5 |
| 5 | Red Dead Redemption | terrain from X_eTaL height fields with LOD, GPU-culled vegetation instancing (compute), atmospheric sky with day and night, volumetric fog and haze, world streaming, GPU particles at scale | 7 |

Every tier runs on Metal and KosmicKrisp on super.local first, then
on the Arch machine (Vulkan, GL) and on the live page (WebGPU).
Windows and Android stay deferred (2026-12-01).

Ray tracing: the M1 Ultra has no ray tracing hardware (Apple GPUs
have it from M3), but Metal runs ray queries on it in shader code;
optional ray-traced shadows and ambient occlusion are planned in Saga
5, measured on the M1 Ultra and an M3 Pro. Mesh shaders: not planned.
Matching Red Dead Redemption is mostly art and budget; the library's
part is the techniques, behind a small interface.

Order: Saga 2b's native steps (tiers 0 and 1, no X_eTaL needed),
then Saga 2 (the bridge, ending with the X_eTaL maze), Saga 3 (tier 2), Saga 5 (tiers 3 and 4), Saga 7
(tier 5). Saga 4 (browser parity) follows each tier on the live page
rather than waiting; Saga 6 (evolving-game) after Saga 5.

## Saga 2b -- first-person basics (tiers 0 and 1)  [native steps DONE 2026-12-01 on super.local; archived]

Goal: a small original Wolfenstein-style level, defined by an X_eTaL
array, walked through in first person: demo `04-maze`. Steps (host
super.local unless noted):

| #  | Step slug        | Delivers |
| -- | ---------------- | -------- |
| 1  | first-person-camera | done 2026-12-01: the camera (graphics-math, unit tested), the `walk` scene (a block level as one mesh, a golden), WASD and mouse look in the native demo; the depth buffer already existed (since the cube) |
| 2  | textures         | done 2026-12-01: procedural original textures (brick, stone, planks, tiles) with linear-light mipmaps, one array texture, nearest and linear samplers (`--filter`), world-space UVs, the walk level textured, goldens; PNG loading and texture ids through the Saga 2 registry wait for later steps |
| 3  | grid-level       | done 2026-12-01: `Grid` (cell codes 0 open, 1-4 wall materials; errors, never panics), `grid_mesh` (only faces toward open cells), the map text (`levels/maze.map`, errors by line and column), the `maze` scene, wall collision with sliding in the demo (P9); goldens on Metal, KosmicKrisp, MoltenVK |
| 4  | sprites-and-fog  | done 2026-12-01: sprites upright and facing the camera about the vertical axis, one instanced draw, alpha cut-out, original art drawn in code (lamp, barrel, plant); exponential fog in the lit and sprite shaders (density in the camera uniforms, 0 is none); cell light (`,` dark cells; `Grid::with_light`); the level as `Level` (grid, start, sprites: the arrays the bridge will send); goldens on Metal, KosmicKrisp, MoltenVK |
| 5  | basics-retro     | done 2026-12-01: this retrospective; the X_eTaL maze handed to Saga 2 (demo-maze) |

### Saga 2b retrospective (native steps, 2026-12-01)

- Delivered on super.local in one evening: a first-person camera, the
  walk scene, procedural textures with linear-light mipmaps and two
  filters, a grid level from a map with wall collision, sprites in one
  instanced draw, fog and cell light. Every scene has goldens that pass
  unchanged on Metal, KosmicKrisp and MoltenVK: no backend needed its
  own golden.
- Untextured and unfogged scenes stayed byte-identical as features
  were added (a white texture layer, fog density 0): the earlier
  goldens guarded every step.
- Not yet done by a person: walking with the keys and the mouse. The
  input code is unit tested, but nobody has held W yet. The textured
  walk scene ran in a window on Metal only.
- Not run on the Arch machine or the live page. The live page still
  shows the triangle and cube; the first-person scenes need input
  there (Saga 4).
- What Saga 2's bridge needs, now concrete: a level is three arrays
  (cell codes and cell light, width x depth bytes each; sprites as
  x, z, kind), and a frame is one camera (position, yaw, pitch). The
  maze is then one grid call, one sprites call and a camera call a
  frame, which suits a bridge whose cost is a call, not a byte.
- Surprise: rustfmt reflowing code between an edit and the next made
  two scripted edits miss; reading the formatted code first avoids it.

Order (revised 2026-12-01, the user's request "more of Saga 2b, then
Saga 2, in whatever order makes the most sense"): the steps that need
no X_eTaL run first (1-5 above), then Saga 2 builds the bridge and
ends with the X_eTaL maze (`demos/04-maze.xtl`, formerly step 6 here)
as its payoff demo. glTF import moves to Saga 5, where the rooms and
the Blender assets need it. Checking on the Arch machine and the live
page (formerly step 7) happens per step where cheap, and in the
retros.

## Saga 3 -- array instancing and the benchmark lab  [DONE 2026-12-09 on super.local (Metal, KosmicKrisp, MoltenVK) and large12 (NVIDIA Vulkan, llvmpipe)]

Goal: the array language's advantage, measured. Demo `03-instancing`:
100 to 100,000 cubes from X_eTaL-generated transform arrays, one
instanced draw per mesh and material; incremental buffer updates;
`graphics-bench` with recorded environments (host, GPU, driver,
backend, resolution, vsync); a report comparing Metal and Vulkan on
KosmicKrisp on super.local, Vulkan on the Arch machine's NVIDIA GPU,
DX12 on Windows and Vulkan on Android.

Steps  [started 2026-12-04 with step 0; steps 1-7 proposed for review], kept in sagas/instancing/
(`just start-saga instancing` once Saga 2 is archived). Windows and
Android stay deferred, so the report covers super.local and the Arch
machine. Host super.local unless noted:

| #  | Step slug        | Host        | Delivers |
| -- | ---------------- | ----------- | -------- |
| 0  | drag-choice      | super.local | done 2026-12-04 (agentrail step 1; added at the user's request after trying the maze by hand): in demos/04-maze.xtl a drag grabs the view by default, `i` switches to moving the camera, `grab` at the top picks the start; tests in both modes |
| 1  | sprites-in-place | super.local | done 2026-12-04 (agentrail step 2): `Sprites::set` writes the instance buffer in place, growing it to at least twice only past its capacity; `sprites_set` uses it. Placing 1 sprite from X_eTaL 0.71 to 0.023 ms, 10,000 5.4 to 4.6 ms (from Rust 1.3 to 0.53 ms); goldens unchanged on Metal, KosmicKrisp, MoltenVK. Proposed: `sprites_set` rewrites the instance buffer only (grown when the count grows), not the pipeline and art; a test that a set keeps the pipeline; bridge-cost rerun (placing 1 sprite well under 0.7 ms) |
| 2  | instances        | super.local | done 2026-12-04 (agentrail step 3): rows of 8 Floats (x y z, yaw, scale (0 hides), r g b multiplying the mesh's colors), rows from 0; new crates graphics-arrays (the array checks, moved out of graphics-ops, and the rows') and graphics-instanced (the drawer, instanced.wgsl; shares the lit mesh's buffers); id kind 7, a set of instances; `instances_set` writes rows in place, its bytes counted in the next frame's metrics; goldens instances-100 and instances-10000 on Metal, KosmicKrisp, MoltenVK; ops_cost: 100,000 drawn in one call (0.08 ms of CPU), every row set 1.0 ms, a tenth 0.1 ms. Proposed: graphics-ops `instances_create(mesh, transforms)` (one row a cube: x y z, yaw, scale, color index; shape checked with messages) and `instances_set(id, first_row, rows)`, a partial update in place; one instanced draw per mesh; metrics count bytes uploaded; goldens at 100 and 10,000 on Metal, KosmicKrisp, MoltenVK |
| 3  | instances-bridge | super.local | done 2026-12-04 (agentrail step 4): `instances` and `instances_set` in the extension, `mesh gx:i_nstances! rows` and `(set c_at first) gx:r_ows! rows` in the facade (rows from 0, as mesh indices); host/tests/instances.xtl builds the 100-cube field in X_eTaL and draws the instances-100 golden, moves 20 rows and puts them back; reg-rs graphics-types and host-ext-list rebased. bridge-cost at 10,000: every row 11.6 ms from X_eTaL (0.11 from Rust), a tenth 1.07 ms, a draw 0.12 ms. Proposed: the extension and facade functions for step 2 (`gx:i_nstances!`, `gx:s_hift!` or as named then), graphics-types rebased; a test that an X_eTaL-built array draws the step 2 golden |
| 4  | demo-instancing  | super.local | done 2026-12-04 (agentrail step 5): the field (graphics-arrays `field`, `field_eye`; the same formula in X_eTaL): n cubes bobbing and turning; `xetal-gfx demo instancing` (scene `instancing`, graphics-instanced `Field`, keys 1 to 4 and m, 60 fps at 1,000 on screen) and demos/03-instancing.xtl (four sets made at the start, every row or a tenth a frame, timing from `[]TS`); golden instancing-1000 on Metal, KosmicKrisp, MoltenVK, drawn by both; reg-rs demo-03-instancing. From X_eTaL a frame's work: 10,000 cubes 18.8 ms every row, 2.8 ms a tenth; 100,000 about 250 ms and 28 ms. Keys by hand not yet tried. Proposed: `demos/03-instancing.xtl` and `xetal-gfx demo instancing`: 100 to 100,000 cubes from transform arrays computed in X_eTaL, moving (all of them, or only some, sent in part); keys change the count; host/tests and reg-rs as for the other demos |
| 4a | far-plane        | super.local | done 2026-12-05 (agentrail step 6, the user's report): key 4 (100,000 cubes) showed nothing; the first-person far plane went from 200 m to 1,000 m so every field the demo offers is seen whole; tests in graphics-arrays and graphics-wgpu; goldens unchanged. At 4:3 the two nearest corner cubes of the 10,000 field are trimmed by half a cube (field_eye; left as is) |
| 4b | fog-msaa         | super.local | done 2026-12-05 (agentrail step 7, the user's choice): the moire at 100,000 cubes. Fog for fields over 1,000 (graphics-arrays `field_fog`: 0.8 over the eye's distance to the field's center; demos/03-instancing.xtl the same through `gx:f_og!`); 4x multisampling in every pipeline and pass (new crate graphics-targets: SAMPLES, the multisampled attachments, the color attachment resolving into the target), offscreen, windows and graphics-ops targets alike; all goldens rewritten and matched on KosmicKrisp and MoltenVK; a test against a frame drawn at twice the size (mean difference 9.7 before, 2.2 after). The instancing view is fixed: walking it is a possible later step |
| 5  | bench-lab        | super.local | done 2026-12-05 (agentrail step 8): crate graphics-bench and `xetal-gfx bench` (cases triangle, cube, maze and the field at 100 to 100,000, every row or a tenth; offscreen each frame waited for, or each case a window through `xetal-gfx demo --count --rows`); the environment recorded (host, OS, GPU, driver and its version, backend, size, vsync, samples, screen sharing, runner, commit); `just bench DRIVER [MODE]` and `just bench-xtl DRIVER` (bench/bench.xtl), JSON under bench/results/; docs/bench.md. Found: offscreen, KosmicKrisp fastest (100,000 cubes 1.69 ms against Metal 2.14, MoltenVK 2.27); from X_eTaL about 2.7 us a cube sent, the bridge not the drawing. Window runs were display-paced under Screen Sharing: rerun unshared. Proposed: `graphics-bench` (a crate and `xetal-gfx bench`): fixed scenes at fixed counts, recorded environment (host, GPU, driver, backend, resolution, vsync), JSON results under bench/; the same runs from X_eTaL (through xetal-xg) and from Rust; Metal vs KosmicKrisp; docs/bench.md |
| 6  | bench-arch       | Arch        | done 2026-12-09 (agentrail step 9): Rust offscreen benchmarks on NVIDIA Vulkan, Mesa GL and Lavapipe, plus the X_eTaL field benchmark on NVIDIA Vulkan; all five pinned host golden tests passed and the four demos ran in remote X11; bench/results/, docs/bench.md, docs/platforms.md |
| 6a | forma-small-asks | super.local | done 2026-12-09 (agentrail step 10; try-3D-modelling-engines' asks T5 and T8, read at try-3D-modelling-engines 07b7426, done on super.local while step 6 ran on Arch): meshes over 65,536 vertices take 32-bit indices (graphics-math `Indices`, 16-bit kept while they fit; the lit and instanced draws set the format from it); light given off: `glow` (r g b) on a lit mesh, a grid or a set of instances, added after the lighting and before the fog (lit.wgsl, instanced.wgsl; the camera uniforms carry it, 192 to 208 bytes), a set starting with its mesh's and multiplying it by each row's color; graphics-ops `glow_set`, the extension's `glow`, the facade's `gx:g_low!`; goldens mesh-69696 and glow-fog on Metal, KosmicKrisp and MoltenVK, drawn alike from Rust and X_eTaL (host/tests/sculta-asks.xtl); reg-rs graphics-types, host-ext-list and demo-02-transformations rebased. Proposed: 32-bit indices for meshes over 65,536 vertices; an emissive color per mesh, added after lighting and before fog, an instance set's scaled by its row's color |
| 6b | instance-transforms | super.local | done 2026-12-09 (agentrail step 11; try-3D-modelling-engines' ask T1): sets of full transforms, 13 Floats a row (x y z, a quaternion made unit length when drawn, 0 0 0 0 hiding, three scales, r g b), scaled, turned, then moved as glTF's nodes; graphics-arrays `transforms` and `Rows` (a set keeps its layout; `gx:r_ows!` reads rows in it), instanced.wgsl `vs_full` (normals by the inverse scale), graphics-ops `transforms_create`, the extension's `transforms`, the facade's `gx:t_ransforms!`; the 100-cube field as quaternions draws the instances-100 golden; golden transforms-city (16 stretched towers, a leaning sign, a tilted slab, a diagonal turn, a hidden box) on Metal, KosmicKrisp and MoltenVK, the same from X_eTaL (host/tests/transforms.xtl). From X_eTaL about 2.1 us a full row (1.26 at 8 Floats; docs/bridge-cost.md). Proposed: a 13-Float instance row (x y z, a quaternion, three scales, r g b) beside the 8-Float one; goldens from Rust and X_eTaL |
| 7  | instancing-retro | either      | done 2026-12-09 (agentrail step 12, on super.local): docs/bench.md across both machines (Metal, KosmicKrisp, MoltenVK, NVIDIA Vulkan, llvmpipe GL and lavapipe; from X_eTaL and from Rust), the README's benchmark section, this retrospective, Saga 5's steps for review below. Proposed: the report (docs/bench.md: Metal, KosmicKrisp, NVIDIA, lavapipe; from X_eTaL and from Rust), README, this retrospective, Saga 5's steps for review, with try-3D-modelling-engines' asks T2, T3, T4 and T6 as its scope (T2 and T3 first) |

### Saga 3 retrospective (2026-12-09)

What worked:

- The array language's shape held: 100,000 cubes are one call to make
  and one draw a frame, from Rust and from X_eTaL alike; rows change
  in place and in part (`gx:r_ows!`), so a frame sends only what moved.
- Each picture drawn from X_eTaL is held to the golden the Rust side
  draws (instances-100, instancing-1000, mesh-69696, glow-fog,
  transforms-city), pixel for pixel in practice, on Metal, KosmicKrisp
  and MoltenVK; the Arch machine passed the X_eTaL host's goldens on
  NVIDIA Vulkan.
- The benchmark lab records where each number was made (host, GPU,
  driver and its version, backend, size, vsync, samples, screen
  sharing, runner, commit), so two machines' files could be laid side
  by side without asking anyone what was run.
- Two machines in parallel: the Arch step ran on large12 while
  super.local answered try-3D-modelling-engines' asks (6a, 6b), the Arch step
  reserved so neither cursor stepped on the other; the Arch branch
  rebased cleanly under the work.
- try-3D-modelling-engines' asks came with evidence (vertex counts, box counts, the
  meshes Sculta reuses), which made T1, T5 and T8 a step each.

What was measured (docs/bench.md, docs/bridge-cost.md):

- A small frame is the submit-and-wait: about 0.1 ms on NVIDIA, 0.24
  to 0.38 ms on the M1 Ultra. KosmicKrisp is the fastest macOS driver
  for large fields (100,000 cubes 1.69 ms against Metal's 2.14).
- Large fields are CPU work: computing and copying rows. large12 is
  2.3 to 2.9 times slower than super.local on every runner, the GPU
  not being the limit on either.
- From X_eTaL a row costs what its Floats cost over the text bridge:
  about 2.7 microseconds a field cube on the M1 Ultra (rows computed
  and sent), 1.26 to set an 8-Float row, 2.1 a 13-Float row. At 60 Hz
  that is 1,000 cubes moving every frame or 10,000 a tenth at a time.

Surprises:

- Key 4 (100,000 cubes) drew nothing: the far plane (200 m) was nearer
  than the field (4a, the user's report). Then the field shimmered
  (moire): fog and 4x multisampling cut the difference from a frame
  drawn at twice the size from 9.7 to 2.2 (4b, the user's choice).
- Window numbers taken under Screen Sharing were all about 120 frames
  a second, paced by the display: the screen-shared flag was added
  because of it, and those runs are kept but not compared.
- The camera uniforms grew (fog, then glow), and every test and
  baseline that counts bytes uploaded moved with them (192 to 208).
- sw-checklist was updated (2026-12-08) mid-saga: it now counts lib.rs
  as a module and walks the pinned clones in work/, so the gate's
  checklist fails on 17 limits in our crates that passed before (and
  hundreds in work/). Nothing this saga added is among them.

Not done:

- Window runs with the screen unshared, on super.local.
- GL on NVIDIA (device creation failed: `Parent device is lost`); the
  GL column is llvmpipe.
- The CPU in the bench environment; a 120-frame NVIDIA rerun for its
  two outliers; bench.xtl's 26.7 ms against the demo's 18.8 ms at
  10,000 cubes.
- Walking the instancing view (offered, not asked for); the field's
  motion computed on the GPU (Saga 7's compute).
- Windows and Android (deferred since 2026-12-01).

Decisions for the user:

- The gate's sw-checklist: skip work/ and split the 17 crates and
  modules to the new limits (a refactor step), or skip work/ and pin
  the earlier rules.
- Whether try-3D-modelling-engines' GLBs may be copied into tests/ as glTF fixtures
  (Saga 5's gltf step), or the step makes its own.


## Saga 4 -- browser parity

Goal: the Saga 1-3 demos in the browser: Rust to WASM, WebGPU, Yew and
Trunk, published to GitHub Pages from a local build.

Started early, outside the sagas (2026-12-01, the user's request): a
first live page with the Saga 1 triangle and cube (graphics-web,
WebGPU only, trunk, the committed pages/ published by the Pages
workflow, the sibling repositories' footer). Saga 5's step 5w
(2026-12-14, the user's request) put every native scene on it, with
their keys. Saga 4 decides on Yew and the rest.

## Saga 5 -- realistic rendering

Goal: tiers 3 and 4 of the rendering roadmap. First the Quake tier:
glTF rooms, skybox, fog, clustered forward point lights, particles
(`05-rooms`). Then the modern tier: PBR materials, normal maps,
cascaded and point-light shadows, HDR (tonemapping, bloom, exposure),
image-based lighting, SSAO, MSAA then TAA, skeletal animation
(`08-animation`, moved here from Saga 7), decals; glTF import (moved
here from Saga 2b); the Blender-generated evolving-game assets; the
castle scene (`09-castle`). Terrain moves to Saga 7. Optional ray
tracing (below) follows shadow maps and SSAO, as their alternative.

### Saga 5 steps  [APPROVED 2026-12-09; kept in sagas/realistic/, step numbers there one more, after step c]

try-3D-modelling-engines' asks (try-3D-modelling-engines docs/xetal-graphics-asks.md) set the start: its
models, rigs and castles are the first assets the tiers draw. T2 and
T3 come first because PBR, shadows and the rest light what glTF
brings in. Host super.local unless noted; each tier is then run on
the Arch machine.

Forma was renamed Sculta, and try-forma try-sculta (noted 2026-12-16),
then try-sculta try-3D-modelling-engines (noted 2026-12-23); the names
here follow, except dated history and the step slug forma-small-asks.

| #  | Step slug   | Host        | Delivers |
| -- | ----------- | ----------- | -------- |
| c  | checklist   | super.local | done 2026-12-09 (agentrail step 1): the gate's sw-checklist runs scripts/checklist.sh (`just checklist`): crates/ from the root, host/ and extension/rust/ from their own directories, work/'s pinned clones left out; eight modules moved into new crates re-exported where they were (graphics-driver, graphics-size, graphics-camera, graphics-scene, graphics-probe, graphics-controls, graphics-platform, xetal-ext-graphics-input) and five modules split (first-person sight, grid collision, gpu opening, the web page's clock and tests, macOS loader tests); every test, golden and baseline unchanged; just gate passes in full. Proposed: first (the user, 2026-12-09: sw-checklist errors before features): the gate checks only this repository's workspaces, and every crate and module of ours is brought within sw-checklist's limits, behavior unchanged |
| 0  | node-trees  | super.local | done 2026-12-09 (agentrail step 2): graphics-tree (no GPU: making with checks, composing rows and joint angles; one angle a joint, so parts need none), graphics-instanced's Rig (a full-transform set a distinct mesh, so a frame is a draw a mesh), ops tree_create and tree_pose, Kind::Tree, `gx:t_ree!` and `gx:p_ose!`; goldens tree-arm-rest and tree-arm-60 on Metal, KosmicKrisp, MoltenVK from Rust and X_eTaL (the host test now opens the backend XETAL_GFX_BACKEND names). The composition is its own crate rather than graphics-math, which is at its module limit. Proposed: ask T2: a node tree made once (meshes, each with a parent and a rest transform as a T1 row), a frame's local transforms in one call (a row a node), composed in the renderer; a joint-angle form (axis, pivot, angle a joint) so a track drives a rig with no math in the program; try-3D-modelling-engines' robot arm as a golden, from Rust and X_eTaL |
| 1  | gltf        | super.local | done 2026-12-09 (agentrail step 3): graphics-gltf (the gltf crate, GLB only, no GPU: nodes parents first, in the file's order when it already is so; meshes once; linear base colors as vertex colors; emissive times KHR_materials_emissive_strength as glow; textures, skins, required extensions, lines and points refused by name), graphics-rigs (a Rig from a model; the Trees view: load, node by name, rest rows), `gx:g_ltf!`, `gx:n_ode!`, `gx:r_est!`; three of try-3D-modelling-engines' GLBs in tests/fixtures/sculta; goldens gltf-arm-rest, gltf-arm-turned, gltf-goblin, gltf-castle on Metal, KosmicKrisp, MoltenVK from Rust and X_eTaL. graphics-ops and the extension were at their module limits: their tree operations went up into graphics-rigs and the extension's trees crate (with its state crate). Proposed: ask T3: `gx:g_ltf! path` loads a GLB keeping its nodes as a node tree, its meshes once, names to indices, base color and emissive (T8); 32-bit indices (T5) for large meshes; Sculta's GLBs as the test set |
| 2  | materials   | super.local | done 2026-12-10 (agentrail step 4): a Surface a lit mesh, grid or set (graphics-camera: glow, metallic, roughness, alpha; plain surfaces keep the diffuse lighting, so every earlier golden is unchanged), glTF's metal-roughness in shaders/wgsl/lib/shade.wgsl (GGX, a constant sky reflection until image-based lighting), translucent things drawn blended after the opaque ones, the farthest first (graphics-draw), glTF materials read (alphaMode, cutoff), `gx:m_aterial!`; goldens materials-spheres and materials-glass, the four gltf goldens reblessed (lit by their materials; the castle's sea translucent), on Metal, KosmicKrisp, MoltenVK from Rust and X_eTaL. Normal maps moved to step 5a (textures): no fixture has one, and textures are refused until then. Proposed: ask T6: metallic, roughness and alpha a mesh or set (glTF's metal-roughness), translucent meshes drawn after the opaque ones, sorted; normal maps |
| 3  | rooms       | super.local | done 2026-12-10 (agentrail step 5): levels/rooms.map and the GLB made from it (graphics-rooms writes it; `just rooms-glb`), loaded as a tree; clustered forward point lights (graphics-clusters makes the lists, 16x9x24 clusters, on the CPU; graphics-lights binds them as group 1 of every lit shader; lib/lights.wgsl), a sun strength a set of lights carries (no shadows yet); a sky and sprays of particles worked out for any time (graphics-effects); `gx:l_ights!`, `r_elight!`, `s_un!`, `s_ky!`, `s_pray!`, `a_t!` (graphics-stage); `xetal-gfx demo rooms` (graphics-room-scene), demos/05-rooms.xtl; goldens rooms-start, rooms-courtyard (from Rust, the operations and X_eTaL) and rooms-1024, on Metal, KosmicKrisp, MoltenVK; bench cases rooms-16, -256, -1024. Not done: fog in the rooms (the maze has it), baked lightmaps (optional in the roadmap); the window demo not seen (the window was hidden) |
| 3a | xetal-repin | super.local | added and done 2026-12-11 (agentrail step 6, the user's go; ask T7): XETAL_COMMIT moved to X_eTaL c8b09e7a (from bcdd3530, 193 commits: `d_ata<`, `.xtln`, `[]ARGS`) while X_eTaL-extensions still pins bcdd3530; `scripts/pins.sh --check` now holds that the extensions' X_eTaL is ours or an ancestor of it, and their SDK and loader still build on ours; xetal-xg follows X_eTaL's own CLI (the words after the program as `[]ARGS`, the scripted events into the drawing store), tested in host/tests/args.rs; `just repin-xetal [REF]` moves the pin again; xetal-x (the extensions' host) no longer builds on our X_eTaL, so the facade's types are pinned through xetal-xg; every X_eTaL golden unchanged |
| 3b | extensions-repin | super.local | added and done 2026-12-12 (agentrail step 7): EXTENSIONS_COMMIT a94d3824, which pins X_eTaL c8b09e7a as we do, so the pins pair again; xetal-x builds and pins the facade's types again |
| 4  | shadows     | super.local | done 2026-12-12 (agentrail step 8): graphics-cascades (no GPU: the sun's 3 cascades over the nearest 60 m of the view, practical splits, texel-snapped; a light's 6 faces), graphics-lights' ShadowMaps (depth arrays: 3 layers at 2048 for the sun, 6 a casting light at 512, at most 8 lights; one texel when off, so every earlier golden is unchanged) and Caster, graphics-shadows (depth-only passes for meshes, yaw sets and full sets: shadow.wgsl), lib/lights.wgsl's 3x3 comparison lookups with a normal offset; the 2D-array faces stand in for cube maps (WebGPU and GL have no cube arrays everywhere); `gx:s_hadows!` (sun 0 or 1, casters 0 to 8); the rooms at the full sun with the braziers' lights first and casting, wall cells capped (the sun leaked through their open tops); goldens rooms-start, -courtyard, -1024 re-blessed and rooms-shadows new (with checks that the wall and fountain shadows are dark), on Metal, KosmicKrisp and MoltenVK, from Rust, the operations and X_eTaL; the cost in the bench (rooms-256-unshadowed: shadows add 0.9 to 1.4 ms). `xetal-gfx demo rooms` seen in a window at last (60 fps with vsync, 117 draws a frame, its capture checked by eye). Left: a faint contact line where a wall meets the ceiling |
| 5  | hdr         | super.local | done 2026-12-13 (agentrail step 9): graphics-environment (no GPU: a sky made a map by direction, 64 by 32, blurred by GGX for roughness 0 to 1 over 5 levels, and its irradiance), graphics-lights' surroundings (the levels and irradiance as half-float textures, group 1 bindings 8 to 10; `ambient`, a white light's strength, 0.15 unless set, so every earlier golden is unchanged), lib/shade.wgsl's image-based lighting (split sum, Karis' fit for the scale and bias), graphics-post (frames drawn into Rgba16Float with a sampled depth; SSAO from the depth, 16 samples in a 4x4 rotated pattern blurred out in the composite; bloom by 13-tap halvings and tent spreads over 6 levels; exposure; Khronos PBR Neutral; no settings: copied as drawn), the operations drawing every frame in HDR (`target_post`; every earlier golden still matches through the copy), `gx:p_ost!`, `gx:a_mbient!` (try-3D-modelling-engines' night, asked in its notes), `gx:s_kylight!`; the rooms finished (exposure 1, bloom 0.04, occlusion 0.8) but lit by a white light, not the sky (they are roofed; the sky lit their floors blue); goldens rooms-start, -courtyard, -1024 re-blessed, rooms-shadows kept (drawn unfinished, it matches as it was), materials-sky and post-bloom new; on Metal, KosmicKrisp and MoltenVK, from Rust, the operations and X_eTaL (host/tests/post.xtl, demos/05-rooms.xtl); the cost in the bench (rooms-256-unfinished: finishing adds 1.3 to 1.7 ms at 960x720); demo key f; the window demo not seen (the screen was locked). Left: ambient occlusion at half size, if its cost matters; the environment from images (HDRIs) when an asset wants one |
| 5w | live-page   | super.local | done 2026-12-14 (agentrail step 10; Saga 4 work inserted at the user's request): the live page shows every native scene by its buttons (triangle, cube, walk, maze, instancing, rooms; `#rooms` in the address), with the native demo's keys: graphics-play (no GPU: walking, looking, the scenes' keys, as KeyboardEvent codes), graphics-web's input (pointer lock on a click, dragging where the browser refuses it); the rooms with shadows and finishing run within WebGPU's default limits as they are, the level and the GLB already in the build. `just check-pages` checks pages/ in headless Chrome (each scene draws with no error, the keys answer, walking and dragging move the view, screenshots); `just warnings` now clippies the page's crate for wasm32. Left: pointer lock and a real display by hand; other browsers |
| 5a | textures    | super.local | done 2026-12-15 (agentrail step 11; added 2026-12-10, out of materials): graphics-gltf decodes the GLB's PNG and JPEG images once and gives each mesh its maps (base color, metal-roughness, emissive, normal with its scale applied, occlusion with its strength applied), reads TEXCOORD_0 and TANGENT, computes tangents for a normal map without them; graphics-maps uploads them (sRGB or data, mipmaps averaged as each is: graphics-image's mip_chain_linear); Vertex gains its tangent; lib/maps.wgsl in the lit and instanced shaders, a mesh without maps reading plain 1x1 ones (every earlier golden unchanged); the fixture tests/fixtures/textured written by graphics-gltf's tests (a cube with every map, a panel with its tangents); golden gltf-textured on Metal, KosmicKrisp, MoltenVK from Rust and X_eTaL. Still refused by name: a second set of texture coordinates, images outside the GLB, a base color map with alpha. Samplers are the renderer's (repeating) |
| 6  | skinning    | super.local | done 2026-12-17 (agentrail step 12; ask T4, `08-animation`): graphics-gltf reads skins (JOINTS_0, WEIGHTS_0 up to four a vertex, joints counted as the tree's nodes, inverse bind matrices); graphics-skin (no GPU: joint matrices, weights made whole, skinning on the CPU as the reference); graphics-skinning (a compute pass writes the posed vertices into the buffer the mesh is drawn from, so every pipeline draws it posed unchanged; an adapter without compute is an error); a rig's skinned meshes posed by the same rows as its nodes; no skinned GLB exists in try-3D-modelling-engines, so graphics-gltf-write writes a tube on three joints and try-3D-modelling-engines' goblin made skinned (each part weighted to its own node): skinned and rigid goblins draw one golden at rest and posed; demos/08-animation.xtl animates the pair; graphics-gltf-maps split out of graphics-gltf (sw-checklist's module count) |
| 7  | castle      | super.local | `09-castle`: a Sculta castle with its trees instanced, lit, shadowed and fogged; TAA and decals if time allows |
| 8  | rt          | super.local, then the M3 Pro and Arch | the ray-tracing steps below (probe, shadows, AO, bench) |
| 9  | tiers-arch  | Arch        | every Saga 5 golden and demo on NVIDIA Vulkan and lavapipe; the benchmark rerun (120 frames, the CPU recorded) |
| 10 | retro       | either      | the report and retrospective |

Ask T7 (pins with `d_ata<` and `[]ARGS`, and `xetal-xg` passing a
program's arguments) was taken 2026-12-11 (step 3a) without waiting
for X_eTaL-extensions: XETAL_COMMIT may run ahead of the X_eTaL the
extensions pin, as long as their SDK and loader build on it. More
X_eTaL changes are coming; `just repin-xetal` takes them. On
2026-12-12 (step 3b) X_eTaL-extensions moved to the same X_eTaL
(a94d3824), EXTENSIONS_COMMIT followed, and the pins pair again.

### Ray tracing, where the GPU offers it  [PROPOSED 2026-12-01]

The user asked for ray tracing acceleration where it is detected (an
M3 Pro is available for testing). What was found on super.local
(wgpu 30.0.2, read in wgpu-hal's Metal adapter):

- wgpu offers inline ray queries (`EXPERIMENTAL_RAY_QUERY`: build
  acceleration structures, cast rays from any shader; experimental,
  its API may change) on Vulkan and, despite its docs, on Metal: the
  Metal adapter reports it when the device supports ray tracing from
  render pipelines (macOS 15 or later).
- The M1 Ultra reports `ray-query` (`xetal-gfx info`). Metal runs
  ray tracing on M1 and M2 in shader code; M3 and later have
  hardware for it. The feature bit is the same on both, so "present"
  and "fast" are different questions.
- KosmicKrisp reports no ray query: on macOS ray tracing goes through
  Metal only. The Arch machine's NVIDIA RTX GPUs offer it through
  Vulkan (to check there). Browsers: no.

The decisions this suggests (to confirm when the step starts):

- Detection stays by capability (P10): ray tracing is used only when
  the adapter offers `EXPERIMENTAL_RAY_QUERY`, never by GPU name. A
  new profile flag beside G0-G3 (`+rt`), reported by `xetal-gfx info`.
- Speed is measured, not assumed: a short calibration (cast a fixed
  number of shadow rays into a fixed scene) on first use, cached per
  adapter and driver, decides "on" by default only when rays are
  cheap enough for the frame budget; `--rt on|off|auto` overrides.
  M1 Ultra (shader-core ray tracing) and M3 Pro (hardware) give the
  two data points; NVIDIA on Arch a third.
- Uses, each with the raster technique it replaces as the fallback
  and the comparison: ray-traced hard shadows (vs shadow maps), ray-
  traced ambient occlusion (vs SSAO), then reflections. Goldens per
  path; the ray-traced and rasterized images compared under a
  tolerance where they should agree.
- Steps (in Saga 5, after shadows): `rt-probe` (the profile flag,
  `info`, the calibration, on super.local and the M3 Pro), `rt-shadows`,
  `rt-ao`, `rt-bench` (M1 Ultra vs M3 Pro vs RTX, recorded in
  docs/platforms.md). Hosts: super.local, then the M3 Pro (a clone of
  this repository, the same gate), then the Arch machine.
- Risk: the wgpu ray-query API is experimental; the ray tracing code
  stays behind one module so an API change touches one place.

## Saga 6 -- evolving-game integration

Goal: an optional wgpu renderer for evolving-game consuming its shared
scene description, beside the existing SVG and Three.js renderers;
simulation and rendering at separate rates (P9); replay checksums
identical across renderers; start with Castle Defense's Defend the
Bridge level.

## Saga 7 -- compute and scale

Goal: tier 5 of the rendering roadmap, the open world: terrain from
X_eTaL height fields with LOD (`06-terrain`, moved here from Saga 5),
GPU-culled vegetation instancing (compute), indirect drawing where
supported, atmospheric sky with day and night, volumetric fog and
haze, world streaming, GPU particles (`07-particles`); the massive
army demo.

## Research track (independent of the sagas above)

- X_eTaL to WGSL shader generation (the diffuse-lighting example: the
  equation, the X_eTaL, the WGSL, the backend shader, the result).
- `experiments/vulkan-direct` (ash), `experiments/metal-direct`,
  `experiments/kosmickrisp`: only when a measured need appears.
- Slang as a portable shader target, complementary to Mojo.
- Ray tracing: planned in Saga 5 (see "Ray tracing, where the GPU
  offers it"). Mesh shaders: wgpu 30 reports `mesh-shader` on the M1
  Ultra too; not planned until a measured need appears.
- Not planned: OpenXR, Vulkan SC, embedded Adreno (UNO Q) until the
  main track is done.
