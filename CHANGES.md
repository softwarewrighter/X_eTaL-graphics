# Changes

Every commit, newest first, grouped by day in Pacific time, as committed.

Categories: `feat` new capability, `fix` a bug or wrong behavior,
`refactor` structure without behavior change, `test` tests only,
`build` build and tooling, `platform` bring-up or a fix for one
platform or backend, `shader` WGSL shaders, `docs` documentation,
`plan` saga planning and reordering, `release` milestone release,
`chore` agentrail bookkeeping (step complete, saga archive).

Each entry begins with its commit's time (HH:MM, Pacific), as in
X_eTaL; `scripts/check-changes.py` (in the gate) checks the form.

## Versions

Each version is an annotated tag (`git tag -l --format='%(contents)'
TAG` gives its notes).

| Version | Commit | Date | Built against X_eTaL | What |
| ------- | ------ | ---- | -------------------- | ---- |
| (untagged) | main | since 2026-11-28 | -- (no X_eTaL yet) | everything below |

## 2026-12-01

- 23:15 `docs` the platforms saga (1b) closes on super.local (the user's choice): the Android step reserved as deferred, Windows runs deferred; the verified-results matrix marks them so; the goldens table records Linux (NVIDIA, lavapipe) passing against the Metal goldens; README notes the Windows cross-build; docs/plan.md has the Saga 1b retrospective and the new ordering.
- 23:12 `docs` the rendering roadmap proposed in docs/plan.md, for review: tiers after first-person games (Wolfenstein 3D and Doom, Quake, Return to Castle Wolfenstein to modern shooters, Red Dead Redemption open world) mapped to sagas; a new Saga 2b, first-person basics (camera, depth, textures, glTF, a grid-array level, sprites and fog, an X_eTaL maze demo); Saga 5 regrouped around the Quake and modern tiers (animation moved in), Saga 7 around the open world (terrain moved in); hardware ray tracing out of reach on the M1 Ultra.
- 22:59 `chore` integrate the Windows packaging branch with current main.
- 21:04 `docs` the live demo is up (https://softwarewrighter.github.io/X_eTaL-graphics/): checked in Chrome 158 on macOS (cube and triangle, colors as the native captures, about 120 fps, no console errors); README "Try it live" link and images/live-demo.png at the top, a live demo section and the layout; docs/platforms.md browser results; docs/plan.md notes Saga 4 started early.
- 21:01 `feat` the live demo (part 2 and 3): graphics-web (new crate) draws the triangle and the turning cube in a browser canvas with the native demos' renderer through WebGPU only, no WebGL fallback (a browser without WebGPU is told so), the scene from buttons or the address (#cube), the frame timing line each second; surfaces render through an sRGB view where the surface format has none (a browser canvas), so colors match the goldens (pick_format, render_format, tested); web/index.html (trunk) with a footer as the sibling live demos have (copyright, license, repository, X_eTaL live, the extensions' demos, the build's host, commit and time); `just pages` (scripts/build-pages.sh) builds it into the committed pages/, `just serve-pages` previews it, and .github/workflows/pages.yml (the extensions repo's) publishes pages/ on push.
- 20:57 `build` the renderer builds for the browser (live demo, part 1): opening a GPU with a surface is async (`Gpu::with_surface`, the native demo blocks on it with pollster), frame timing uses web-time (std::time::Instant does not run in a browser; the same type natively), and `check-targets` checks wasm32-unknown-unknown too.
- 20:50 `refactor` sw-checklist cleanup (the failures the Arch machine reported): the window demo and the platform code move to a new crate, graphics-demo (app, frame, window, platform), so no module has more than 7 functions (demo.rs had 14) and graphics-native has 4 modules; Scene and SceneParams move to graphics-scenes, the surface configuration helpers to their own module, and the frame Report to its own module in graphics-metrics; `xetal-gfx --help` gains a long description, backends, examples and AI coding agent instructions (`-h` stays short), help golden rebaselined. Measured here by counting (sw-checklist is not installed on super.local); behavior unchanged: gate green, demo and Vulkan loader rechecked.
- 20:43 `docs` add manual Windows GPU testing instructions and a PowerShell results collector.
- 20:40 `chore` record completion of the Windows cross-build step.
- 20:39 `platform` cross-build and package the Windows CLI on Arch and document DX12 and Vulkan verification.
- 19:55 `platform` merge the Arch lane (PR #1): Linux verified on large12 (RTX 5060 Ti, NVIDIA 620.70.06; Vulkan and GL, X11 and Wayland, goldens on NVIDIA and lavapipe, `just goldens-lavapipe`); its stale copy of the Saga 1 archive dropped for main's completed one; the platforms saga (arch- lane) is the active saga; the Linux rows of the verified-results matrix filled in.
- 19:54 `chore` agentrail: step 10 (foundations-retro) complete; Saga 1 archived.
- 19:54 `docs` Saga 1 (foundations) closes for macOS (step 10, foundations-retro): the verified-results matrix in docs/platforms.md (platform, backend, driver, host, GPU; info, offscreen and window per scene); a README tour with real output (backends, info, Vulkan drivers, an unavailable backend, render, the cube demo); the retrospective in docs/plan.md (Metal vs KosmicKrisp, surprises, six questions for X_eTaL-extensions: host-linked windows, the event loop, resource ids, bridge bandwidth, pinning, scene vs graphics); the proposed Saga 2 steps, for review, and how it follows the deferred platforms saga.
- 19:47 `chore` record completion of the Arch Linux verification step.
- 19:30 `platform` verify Vulkan and GL on Arch Linux and add the Lavapipe golden test recipe.
- 19:21 `plan` the deferred platforms saga (Saga 1b): Saga 1 steps 7-9 (Linux, Windows, Android) plus a retro step kept under sagas/platforms/ until it is started on the Arch machine with `just start-saga platforms` (scripts/start-saga.sh: agentrail init plus one add per step file, tried in a scratch repository); in Saga 1 the three steps stay reserved for it, and step 10 now closes Saga 1 for macOS.
- 19:19 `plan` steps 7-9 (linux-vulkan, windows, android) reserved for the Arch machine, so step 10 runs next on super.local; `agentrail unreserve N` there takes each back.
- 19:19 `chore` agentrail: step 6 (kosmickrisp) complete.
- 19:18 `docs` step 6 closes: the first Metal vs Vulkan over Metal table (KosmicKrisp, MoltenVK) in docs/platforms.md, taken with Screen Sharing connected (about 120 fps for every backend), with its caveats.
- 19:17 `platform` windowed runs on super.local, unlocked (Saga 1 step 6, in progress): the Metal cube with vsync on (62.8 fps, p99 17.62 ms) and images/demo-cube-metal.png; `just compare-macos` (scripts/compare-macos.sh) runs triangle and cube with vsync off on Metal, KosmicKrisp and MoltenVK and prints a table from the JSON reports; the demo banner says "not reported" for Metal's unnamed driver (tested). With a Screen Sharing session connected every backend sits at about 120 fps, so the comparison waits for a run without one.

## 2026-11-29

- 12:19 `platform` Vulkan on Apple Silicon (Saga 1 step 6, kosmickrisp, in progress): Homebrew's vulkan-loader, vulkan-tools, molten-vk and mesa (KosmicKrisp) installed on super.local; wgpu's vulkan-portability feature on macOS; xetal-gfx finds Homebrew's or the SDK's Vulkan loader by itself (restarting once with DYLD_FALLBACK_LIBRARY_PATH, platform/macos.rs, tested); graphics-core `Driver` identifies KosmicKrisp, MoltenVK and llvmpipe from the driver strings (`identified driver:` in `info`, unit-tested over sample strings); the demo's banner and JSON report name the driver; offscreen tests honor XETAL_GFX_BACKEND; `just demo-kk`, `demo-mvk`, `goldens-kk`, `goldens-mvk` select a driver with VK_DRIVER_FILES; triangle and cube on both drivers byte-identical to Metal, so the goldens stay one family; `fix` `demo --capture` had saved nothing since step 5 (the path was taken on the first frame), now with a test. Windowed timings wait for super.local's screen to be unlocked.

## 2026-11-28

- 15:01 `chore` agentrail: step 5 (cube-metrics) complete.
- 15:01 `docs` step 5 closes without the windowed cube run (super.local's screen locked); the run, its JSON metrics and a capture move into step 6.
- 14:52 `feat` the lit, turning cube (Saga 1 step 5, cube-metrics, in progress): graphics-math (new crate: perspective to wgpu's depth 0..1, look-at, the cube's rotation, MVP, camera uniforms, the cube mesh with outward normals and counterclockwise faces; 11 tests); shaders/wgsl/cube.wgsl (Lambert plus ambient); a depth buffer on every target; graphics-scenes (new crate: triangle and cube pipelines, so graphics-wgpu stays at six modules); readback in its own module; `render cube --angle DEG` and tests/golden/cube-30.png (looked at before blessing; the triangle golden unchanged); graphics-metrics counters (draws and bytes uploaded per frame, counted by the renderer) in the per-second line and `demo --json-metrics FILE` (schema 1; an error when no frames were drawn); goldens updated and added.
- 14:17 `chore` agentrail: step 4 (window-triangle) complete.
- 14:17 `feat` the window demo measured and captured (Saga 1 step 4, window-triangle, done): `demo --capture FILE.png` saves the presented frame after a second of drawing (surface copies where the platform allows; BGRA swapped to RGBA, graphics-image `bgra_to_rgba`), so a window can be checked from another room; images/demo-triangle-metal.png at the top of the README; on super.local (unlocked) Metal holds 60.0 fps with vsync on and about 440 fps with vsync off (median 1.44 ms); results and the Screen Sharing attempt in docs/platforms.md.
- 13:54 `feat` the triangle in a window (Saga 1 step 4, window-triangle, in progress): `xetal-gfx demo SCENE [--vsync on|off] [--seconds N]`, `just demo`; winit 0.30 ApplicationHandler, surface configured per window size and vsync, resize, minimize, outdated surfaces reconfigured and lost ones recreated; one Renderer shared by offscreen targets and window surfaces (the triangle golden still passes); graphics-metrics (new crate, no GPU): FrameStats (ring buffer; mean, p50, p99, 1% low fps) and FrameClock (a line each second, a run summary), tested with synthetic times; platform/ module (Linux app name for Wayland and X11, the Android event loop left to the app); a hidden window (screen locked on super.local) pauses drawing instead of spinning a core and still honors --seconds; demo goldens; check-targets ok for all four targets.
- 13:15 `chore` agentrail: step 3 (offscreen-triangle) complete.
- 13:14 `feat` offscreen rendering and golden images (Saga 1 step 3, offscreen-triangle): graphics-image (new crate, no GPU: WxH sizes, RGBA8 images, 256-byte readback row padding, comparison under a per-channel tolerance and a differing-pixel budget, a red-on-gray diff image, PNG files, goldens with per-backend `NAME.BACKEND.png` overrides and XETAL_GFX_BLESS=1); graphics-wgpu: a headless Gpu, shaders/wgsl/triangle.wgsl with vertex colors, render() into an sRGB texture read back to RGBA8, a naga test over every shader; `xetal-gfx render SCENE --out FILE.png [--size WxH]`; `just render`, `just bless`; tests/golden/triangle.png blessed on Metal (one golden shared by every backend until one differs); a deliberately broken shader fails it (14008 of 65536 pixels); four render goldens.
- 13:02 `chore` agentrail: step 2 (adapter-probe) complete.
- 13:02 `feat` `xetal-gfx info [--json]` (Saga 1 step 2, adapter-probe): every adapter wgpu finds for the selected backend, with name, backend, device type, driver, vendor/device ids, key features and limits, and the capability profile G0-G3 classified in graphics-core from features and limits only (`classify`, tested on synthetic sets); JSON schema 1 for the bench tooling; exit 3 when no adapter answers, 2 for a backend the platform lacks; goldens for both error paths and the JSON's shape (scripts/json-shape.py drops host values); on super.local Metal finds the M1 Ultra as G3 and Vulkan finds none yet; docs record macOS 27.2 on super.local (not 26).
- 12:42 `chore` agentrail: step 1 (scaffold) complete.
- 12:42 `feat` the workspace (Saga 1 step 1, scaffold): crates graphics-core (backends, platforms and what each offers, profiles G0-G3, errors; no GPU), graphics-wgpu (backend selection to wgpu's backend sets) and graphics-native (`xetal-gfx`: the --version block, --backend / XETAL_GFX_BACKEND with no silent fallback, `backends [--all]`); the justfile, scripts/gate.sh, scripts/check-targets.sh (cargo check for macOS, Linux, Windows and Android: all four pass on super.local), scripts/reg.sh with six goldens, scripts/check-changes.py; README in the X_eTaL style; this file; docs/platforms.md.
- 12:34 `plan` setup: CLAUDE.md (AGENTS.md a symlink) with the agentrail briefing and this repository's policy, COPYRIGHT and LICENSE (MIT), .gitignore, docs/research.pdf and docs/research.txt, docs/plan.md (decisions P1-P11, the saga roadmap), the foundations saga's ten steps.
- 11:51 `chore` the empty repository.
