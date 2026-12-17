# Platforms

What runs where: the hosts this repository is developed on, the
backends each platform offers, what has been verified on which
machine, and the tools installed to get there. A result is recorded
only after it was run on that machine.

## Hosts

| Host          | Machine                      | OS        | GPU                | Used for |
| ------------- | ---------------------------- | --------- | ------------------ | -------- |
| super.local   | Mac Studio, M1 Ultra, 64 GB  | macOS 27.2 | Apple M1 Ultra    | Metal; Vulkan via KosmicKrisp (and MoltenVK for comparison) |
| large12       | x86_64 workstation           | Arch Linux | RTX 5060 Ti       | Linux Vulkan and GL; Windows cross builds; Android builds |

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
| 2026-12-03 | super.local | macos    | metal   | --     | an X_eTaL program's window through `xetal-xg` (host/tests/window-events.xtl, 64x48 points on a 60 Hz 1920x1080 display, Screen Sharing connected): the window opens, frames draw and present, a frame saved with XETAL_FRAMES looks right; 240 frames (a release build) in 3.86 s, about 62 fps at the display's 60 Hz (41 fps before `gx:n_ext!` kept a steady cadence) | ok |
| 2026-12-03 | super.local | macos    | metal   | --     | demos/01-triangle.xtl through `xetal-xg`: offscreen and window frames (headless) match the triangle golden; on screen, 180 steps (179 frames) in 3.18 s including startup, the display's 60 Hz | ok |
| 2026-12-03 | super.local | macos    | metal   | --     | demos/02-transformations.xtl through `xetal-xg`: offscreen and the first window frame (headless) match cube-30; on screen, 180 steps (179 frames) in 3.14 s including startup, the display's 60 Hz, 1 draw call and 192 bytes uploaded a frame | ok |
| 2026-12-03 | super.local | macos    | metal   | --     | demos/04-maze.xtl through `xetal-xg`: offscreen views (headless) match maze-start and maze-sprites; scripted walks stop at walls; on screen at 960x540, 180 steps (179 frames) in 3.15 s including startup, the display's 60 Hz | ok |
| 2026-12-03 | super.local | macos    | metal   | --     | `just bridge-cost` (release, offscreen, three runs): about 104,000 calls a second over the bridge; 10,000 sprites 5.4 ms from X_eTaL, 1.3 ms from Rust (docs/bridge-cost.md) | ok |
| 2026-12-03 | super.local | macos    | metal   | --     | keys, clicks and drags in an `xetal-xg` window by hand | not run: nobody at the screen (the same events, scripted, reach the program headlessly: reg-rs host-window-events) |
| 2026-12-04 | super.local | macos    | metal   | --     | demos/04-maze.xtl by hand (the user, at the screen): walking with the keys and looking by dragging | ok; a drag then moved the camera (drag right turned right), which felt backwards for a visible drag, so a drag now grabs the view by default and `i` switches |
| 2026-12-04 | super.local | macos    | metal, vulkan | --, KosmicKrisp, MoltenVK | instanced cubes through graphics-ops (100 and 10,000 in one draw; a partial update drawn as the rows made anew): goldens instances-100 and instances-10000 blessed on Metal, matched on KosmicKrisp and MoltenVK (`just goldens-kk`, `just goldens-mvk`) | ok |
| 2026-12-04 | super.local | macos    | metal, vulkan | --, KosmicKrisp, MoltenVK | the instancing scene (1,000 cubes at the start): golden instancing-1000 blessed on Metal, matched on KosmicKrisp and MoltenVK | ok |
| 2026-12-04 | super.local | macos    | metal   | --     | `xetal-gfx demo instancing` (release, 960x720, vsync on, Screen Sharing connected), 3 s: 60 fps at 1,000 cubes, 1 draw and 32,192 bytes a frame; the capture looks right. Keys 1 to 4 and m by hand: not tried (nobody at the screen) | ok |
| 2026-12-04 | super.local | macos    | metal   | --     | demos/03-instancing.xtl through `xetal-xg`: offscreen matches instancing-1000; headless, the work a frame from X_eTaL: 1,000 cubes 2.5 ms every row, 10,000 18.8 ms every row and 2.8 ms a tenth, 100,000 about 250 ms and 28 ms (docs/bridge-cost.md) | ok |
| 2026-12-05 | super.local | macos    | metal   | --     | `xetal-gfx demo instancing` by hand (the user): keys 1 to 3 ok; key 4 (100,000 cubes) a blank window, the field past the camera's 200 m far plane. Far plane now 1,000 m: offscreen at 960x720 the 100,000 field is drawn whole (each cube about a pixel); every golden unchanged on Metal, KosmicKrisp, MoltenVK. On screen again (the user): key 4 shows the field, with a moire pattern (cubes about a pixel apart) | ok |
| 2026-12-05 | super.local | macos    | metal, vulkan | --, KosmicKrisp, MoltenVK | 4x multisampling in every pass (graphics-targets) and fog for fields over 1,000 cubes: all ten goldens rewritten on Metal (each looked at: the same scenes, edges smoothed) and matched on KosmicKrisp and MoltenVK. The 100,000 field at 480x360 against one drawn at twice the size and averaged down: mean difference 9.7 a channel before, 6.3 with fog, 2.2 with fog and multisampling (test under 3.5) | ok |
| 2026-12-05 | super.local | macos    | metal   | --     | `xetal-gfx demo instancing` (release, 960x720, vsync off, multisampled), 3 s: 119.8 fps at 1,000 cubes; the capture looks right. Key 4 by hand after the change: not yet tried | ok |
| 2026-12-05 | super.local | macos    | metal, vulkan | --, KosmicKrisp (Mesa 26.3.1), MoltenVK (1.4.2) | `just bench` offscreen at 960x720, 4 samples (docs/bench.md): every case on all three; 100,000 cubes every row 2.14 ms (Metal), 1.69 (KosmicKrisp), 2.27 (MoltenVK). The user reported the moire gone at key 4 | ok |
| 2026-12-05 | super.local | macos    | metal, vulkan | --, KosmicKrisp | `just bench-xtl`: bench/bench.xtl through xetal-xg, all field cases (10,000 every row 26.7 ms, a tenth 2.7 ms); `just bench DRIVER window` runs each case as a window, but with Screen Sharing connected every case shows about 120 fps (display-paced): to be rerun unshared | ok |
| 2026-12-09 | super.local | macos    | metal, vulkan | --, KosmicKrisp (Mesa 26.3.1), MoltenVK (1.4.2) | node trees (try-forma's ask T2): try-forma's robot arm, 14 parts on 6 joint nodes, from one unit box and one unit cylinder, at rest and at frame 60 of its animation: goldens tree-arm-rest and tree-arm-60 blessed on Metal, matched on KosmicKrisp and MoltenVK, from Rust (graphics-ops) and from X_eTaL (host/tests/trees.xtl through xetal-xg); 2 draws a frame; the pivots at frame 60 within 0.01 mm of try-forma's own check | ok |
| 2026-12-09 | super.local | macos    | metal, vulkan | --, KosmicKrisp (Mesa 26.3.1), MoltenVK (1.4.2) | glTF (try-forma's ask T3): try-forma's robot arm (15 nodes, 7 meshes, 7 draws), the arm with its waist turned by name, the goblin (glowing eyes) and the coastal castle loaded from GLBs (tests/fixtures/forma): goldens gltf-arm-rest, gltf-arm-turned, gltf-goblin and gltf-castle blessed on Metal, matched on KosmicKrisp and MoltenVK, from Rust (graphics-ops) and from X_eTaL (host/tests/gltf.xtl through xetal-xg) | ok |
| 2026-12-10 | super.local | macos    | metal, vulkan | --, KosmicKrisp (Mesa 26.3.1), MoltenVK (1.4.2) | materials (try-forma's ask T6): spheres of metal and roughness, and translucent panes given nearest first drawn farthest first (the picture identical to the sorted order): goldens materials-spheres and materials-glass blessed on Metal, matched on KosmicKrisp and MoltenVK, from Rust and from X_eTaL (host/tests/materials.xtl); the four gltf goldens reblessed (lit by their materials, the castle's sea translucent) and matched the same way; every earlier golden unchanged | ok |
| 2026-12-10 | super.local | macos    | metal, vulkan | --, KosmicKrisp (Mesa 26.3.1), MoltenVK (1.4.2) | the rooms (Quake tier): levels/rooms.glb under a sky, 64 and 1,024 moving point lights by clustered forward shading, fire and fountain sprays: goldens rooms-start, rooms-courtyard and rooms-1024 blessed on Metal, matched on KosmicKrisp and MoltenVK, drawn natively, through the operations and from X_eTaL (demos/05-rooms.xtl, start and courtyard); every earlier golden unchanged (no lights, the full sun); offscreen bench rooms-16/256/1024 on all three (docs/bench.md); `xetal-gfx demo rooms` in a window not seen: the window was hidden, no frame drawn | ok (window: not run) |
| 2026-12-11 | super.local | macos    | metal | -- | X_eTaL repinned to c8b09e7a (X_eTaL-extensions still at ecf574e4, its X_eTaL bcdd3530): the extensions' SDK and loader build on it; xetal-xg passes `[]ARGS` and imports `.xtln` with `d_ata<` (host/tests/args.rs); every X_eTaL demo and host golden unchanged through the gate | ok |
| 2026-12-12 | super.local | macos    | metal | -- | X_eTaL-extensions repinned to a94d3824 (it pins X_eTaL c8b09e7a, as XETAL_COMMIT does): the pins pair again, xetal-x builds and pins the facade's types; the gate green | ok |
| 2026-12-12 | super.local | macos    | metal, vulkan | --, KosmicKrisp (Mesa 26.3.1), MoltenVK (1.4.2) | shadows: the sun's cascades and the braziers' lights' faces in the rooms; goldens rooms-start, rooms-courtyard, rooms-1024 re-blessed and rooms-shadows new on Metal, matched on KosmicKrisp and MoltenVK, from Rust, the operations and X_eTaL (demos/05-rooms.xtl); every other golden unchanged; offscreen bench rooms cases on all three (docs/bench.md); `xetal-gfx demo rooms` in a window on Metal, 3 seconds, 60 fps with vsync, its capture as expected | ok |
| 2026-12-13 | super.local | macos    | metal, vulkan | --, KosmicKrisp (Mesa 26.3.1), MoltenVK (1.4.2) | HDR: frames drawn in Rgba16Float and finished (SSAO, bloom, exposure, tonemapping), image-based lighting from a sky; goldens rooms-start, rooms-courtyard, rooms-1024 re-blessed, materials-sky and post-bloom new on Metal, matched on KosmicKrisp and MoltenVK, from Rust, the operations and X_eTaL (host/tests/post.xtl, demos/05-rooms.xtl); every other golden unchanged through the HDR copy; offscreen bench rooms cases on all three (docs/bench.md) | ok (window: not run, screen locked) |
| 2026-12-15 | super.local | macos    | metal, vulkan | --, KosmicKrisp (Mesa 26.3.1), MoltenVK (1.4.2) | Textures from glTF: the textured fixture (tests/fixtures/textured, written by graphics-gltf's tests: a cube with base color, metal-roughness with occlusion, a JPEG emissive ring and a normal map, tangents computed; a panel with its TANGENT and the normal map at 0.6): golden gltf-textured blessed on Metal, matched on KosmicKrisp and MoltenVK, from Rust (graphics-ops) and from X_eTaL (host/tests/gltf.xtl through xetal-xg); every other golden unchanged with the plain maps | ok |
| 2026-12-17 | super.local | macos    | metal, vulkan | --, KosmicKrisp (Mesa 26.3.1), MoltenVK (1.4.2) | Skinning on the GPU (a compute pass, shaders/wgsl/skin.wgsl): the tube (tests/fixtures/skinned, written by graphics-gltf-write) skinned on the GPU matched the CPU reference vertex by vertex; the skinned goblin at rest drew the rigid goblin's golden (gltf-goblin, not reblessed); the rigid and skinned goblins posed by the same rows drew one golden (gltf-goblin-posed); goldens gltf-skinned-tube and skinning-pair blessed on Metal; all matched on KosmicKrisp and MoltenVK, from Rust (graphics-ops) and from X_eTaL (host/tests/skinning.xtl and demos/08-animation.xtl through xetal-xg); every other golden unchanged | ok |

## Verified results matrix

Each cell: verified (with the date), failed, or not run. "Offscreen"
is the scene rendered without a window and compared with its golden;
"window" is the demo in a window, vsync on and off. Details and
numbers are in the tables above and in Linux on Arch below. Windows
is cross-built and packaged on Arch (Windows cross-build on Arch,
below) but not yet run on a Windows GPU; Android is not built. Both
were deferred on 2026-12-01; [windows.md](windows.md) is the
checklist for when a Windows machine is available.

| Platform | Backend | Driver | Host | GPU | info | Offscreen triangle | Offscreen cube | Window triangle | Window cube |
| -------- | ------- | ------ | ---- | --- | ---- | ------------------ | -------------- | --------------- | ----------- |
| macos | metal | (not reported) | super.local | Apple M1 Ultra | verified 2026-11-28 | verified 2026-11-28 | verified 2026-11-28 | verified 2026-11-28 | verified 2026-12-01 |
| macos | vulkan | KosmicKrisp (Mesa 26.3.1) | super.local | Apple M1 Ultra | verified 2026-11-29 | verified 2026-11-29 | verified 2026-11-29 | verified 2026-12-01 | verified 2026-12-01 |
| macos | vulkan | MoltenVK 1.4.2 | super.local | Apple M1 Ultra | verified 2026-11-29 | verified 2026-11-29 | verified 2026-11-29 | verified 2026-12-01 | verified 2026-12-01 |
| macos | vulkan | llvmpipe (Mesa 26.3.1) | super.local | CPU | verified 2026-11-29 (listed) | not run | not run | not run | not run |
| linux | vulkan | NVIDIA 620.70.06 | large12 | RTX 5060 Ti | verified 2026-12-01 | verified 2026-12-01 | verified 2026-12-01 | verified 2026-12-01 (X11, Wayland) | verified 2026-12-01 (X11, Wayland) |
| linux | vulkan | lavapipe (Mesa 26.3.1) | large12 | CPU | not run | verified 2026-12-01 | verified 2026-12-01 | not run | not run |
| linux | gl | NVIDIA 620.70.06 (X11), llvmpipe (Weston) | large12 | RTX 5060 Ti | verified 2026-12-01 | not run | not run | verified 2026-12-01 (X11, Wayland) | verified 2026-12-01 (X11, Wayland) |
| windows | dx12 | | Windows machine | | not run (deferred) | not run (deferred) | not run (deferred) | not run (deferred) | not run (deferred) |
| windows | vulkan | | Windows machine | | not run (deferred) | not run (deferred) | not run (deferred) | not run (deferred) | not run (deferred) |
| android | vulkan | | Android device | | not run (deferred) | not run (deferred) | not run (deferred) | not run (deferred) | not run (deferred) |
| web | webgpu | Chrome 158 on macOS | GitHub Pages | (not reported by the browser) | not run | not run | not run | verified 2026-12-01 (live page) | verified 2026-12-01 (live page) |

Not verified anywhere yet: resize, minimize and Escape by hand on
macOS (the hidden-window path was exercised by the lock screen);
Metal vs Vulkan timings without Screen Sharing.

## The walk scene

The first-person walk scene (2026-12-01, super.local, Apple M1 Ultra).
Textures (step 2): goldens `walk.png` (linear filtering, the start
view) and `walk-crates-nearest.png` (nearest filtering, the plank
crates up close).

| Backend | Driver | Offscreen goldens (walk, walk-crates-nearest) | Window |
| ------- | ------ | --------------------------------------------- | ------ |
| metal | (not reported) | verified (blessed here) | verified untextured and textured (`--filter nearest`), 3 s runs, captured |
| vulkan | KosmicKrisp (Mesa 26.3.1) | verified | verified untextured (3 s run, captured); textured not run |
| vulkan | MoltenVK 1.4.2 | verified | not run |

The cube and triangle goldens did not change with textures: untextured
surfaces sample the plain white layer, which leaves their color as it
was.

The maze scene (steps 3 and 4): goldens `maze-start.png`,
`maze-room.png` (the dark stone room) and `maze-sprites.png` (a lamp
in the fog), reblessed for fog and sprites on 2026-12-01.

| Backend | Driver | Offscreen goldens (maze-start, maze-room, maze-sprites) | Window |
| ------- | ------ | ------------------------------------------------------- | ------ |
| metal | (not reported) | verified (blessed here) | verified with sprites and fog (3 s run, captured, 2 draws a frame) |
| vulkan | KosmicKrisp (Mesa 26.3.1) | verified | verified with sprites and fog (3 s run) |
| vulkan | MoltenVK 1.4.2 | verified | not run |

Wall collision is unit tested (graphics-math), not tried by hand.

The operations X_eTaL drives (graphics-ops, 2026-12-02): the triangle,
`cube-30`, `maze-start` and `maze-sprites` drawn through the API
(arrays in, ids back) match the same goldens, with no overrides, on
Metal, Vulkan via KosmicKrisp and Vulkan via MoltenVK on super.local
(`cargo test -p graphics-ops`, `just goldens-kk`, `just goldens-mvk`).

Not yet tried by hand: walking with WASD and the arrows, mouse look
with the cursor grabbed, Escape releasing then quitting (the runs
above had no input). Not run on the Arch machine. In the browser the
walk and maze scenes are on the live page since 2026-12-14 (below).

## The live demo in browsers

The live page (https://softwarewrighter.github.io/X_eTaL-graphics/),
built on super.local and published from pages/ by the Pages workflow.

| Date | Browser | OS | What | Result |
| ---- | ------- | -- | ---- | ------ |
| 2026-12-01 | Chrome 158 | macOS | the cube (`#cube`) and the triangle by the buttons, on a 2x display (canvas 3384x1574 device pixels), Bgra8UnormSrgb through an sRGB view of the canvas: colors as the native captures; about 115 to 120 fps (the browser paces to the display); no console errors | ok |
| 2026-12-14 | Chrome 159, headless (`just check-pages`) | macOS 27.2, super.local (Apple M1 Ultra, Metal) | every scene by its button: triangle, cube, walk, maze, instancing, rooms, each with no error, at 60 fps (the headless display's pace), Bgra8UnormSrgb; the rooms with 130 draws a frame (shadows and finishing on), 12 with both off at 1,024 lights; keys 4, h, f in the rooms and 4 in the instancing scene answer; W walks and a drag turns the view; screenshots looked at (the rooms' start as the native golden, the maze, 100,000 cubes); no console errors. Not checked: pointer lock (headless Chrome refuses it), a window on a real display | ok |
| -- | Safari 26, Firefox, Edge; Chrome on Linux, Windows or Android | -- | -- | not run |

## Golden images by backend family

One shared golden per scene (`tests/golden/NAME.png`), blessed on
Metal (super.local, 2026-11-28). The triangle test allows a channel
difference of 8 and 0.5% of pixels differing, enough for edge
rasterization differences between backends. A backend whose renders
still differ gets its own `NAME.BACKEND.png`; none needed so far.
Each override is listed here with the reason.

| Golden | Blessed on | Backend-specific overrides |
| ------ | ---------- | -------------------------- |
| cube-30.png | super.local, metal | none (same results as the triangle) |
| triangle.png | super.local, metal | none; vulkan on KosmicKrisp and on MoltenVK match it exactly (2026-11-29); vulkan on NVIDIA and on lavapipe (large12) pass within the tolerance (2026-12-01). Not checked: gl offscreen, dx12 on Windows, vulkan on Android |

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
(graphics-demo `platform/macos.rs`). Loading the library by its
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

## Linux on Arch

On 2026-12-01, large12 ran Arch Linux with kernel 7.3.4-arch1-2 and
an NVIDIA GeForce RTX 5060 Ti (driver 620.70.06). The existing packages
were vulkan-icd-loader and vulkan-tools 1.4.363.0-1, nvidia-utils
620.70.06-1, and mesa 1:26.2.7-1. The host owner installed Weston
15.0.1-3, xdotool 4.20260303.1-1, and vulkan-swrast with
vulkan-mesa-implicit-layers 1:26.3.1-3 through pacman. Rust targets
x86_64-pc-windows-gnu and aarch64-linux-android were added with rustup.

- `xetal-gfx --backend vulkan info` reported the RTX 5060 Ti and NVIDIA
  driver 620.70.06. Explicit `--backend gl info` reported the same GPU
  and OpenGL 3.3.0 NVIDIA 620.70.06.
- The workspace suite, including WGSL validation and NVIDIA Vulkan
  offscreen tests, passed. `just goldens-lavapipe` selects the Mesa CPU
  driver through its Vulkan manifest and runs the offscreen suite. Both
  drivers passed against the existing Metal goldens. All 18 reg-rs
  cases passed.
- X11 ran through the Chrome Remote Desktop Xorg display. Unset
  `WAYLAND_DISPLAY` and `WAYLAND_SOCKET` to select X11 with winit.
  For a native Wayland client, unset `DISPLAY` and set
  `WAYLAND_DISPLAY` to the compositor's socket. Wayland was tested
  under Weston 15.0.1 nested in X11, with Mesa llvmpipe compositing.
  Both scenes ran with vsync on and off in Vulkan and GL. The GL
  demos used NVIDIA under X11 and Mesa llvmpipe under Weston.
- X11 Vulkan resize was verified with a cube capture at 720x540 after
  starting at 960x720. The native Wayland cube accepted a maximize
  configure of 1280x748 in Weston on Xvfb and continued rendering.

Release Vulkan runs used 960x720 windows and three seconds per run.
The figures include presentation and compositor overhead in these
remote and nested sessions.

| Window system | Scene | Vsync | fps | Mean ms | p50 ms | p99 ms | 1% low fps |
| ------------- | ----- | ----- | --- | ------- | ------ | ------ | ---------- |
| x11 | triangle | on | 60.7 | 16.48 | 14.87 | 34.18 | 29.0 |
| x11 | triangle | off | 69.7 | 14.34 | 12.78 | 29.44 | 30.2 |
| x11 | cube | on | 75.4 | 13.27 | 12.35 | 20.16 | 30.6 |
| x11 | cube | off | 75.5 | 13.25 | 12.17 | 19.91 | 37.5 |
| wayland | triangle | on | 41.8 | 23.94 | 23.41 | 33.99 | 11.5 |
| wayland | triangle | off | 602.7 | 1.66 | 0.73 | 15.09 | 43.4 |
| wayland | cube | on | 42.6 | 23.45 | 22.71 | 46.28 | 14.6 |
| wayland | cube | off | 391.8 | 2.55 | 0.80 | 30.94 | 25.3 |

The Arch gate passed formatting, Clippy, tests, CLI goldens, and
Markdown checks. Cross-target checks passed for Linux, Windows GNU,
and Android. macOS was skipped because its Rust target was absent.
The installed sw-checklist reported the same nine failures on the
starting revision and on this change, covering existing Rust module
limits and CLI help checks.

## Windows cross-build on Arch

On 2026-12-01, large12 used the x86_64-pc-windows-gnu Rust target
with MinGW-w64 GCC 16.2.0-2 (CRT 14.0.0-1) and ZIP 3.0-14. The host
owner installed the MinGW toolchain with pacman. The GNU target was
already installed and uses Arch's packaged Windows linker and runtime
import libraries. This keeps the Linux build independent of a
separate MSVC SDK installation.

`just build-windows` writes `work/xetal-gfx-x86_64-pc-windows-gnu.zip`.
On large12 the release link produced an x86-64 PE32+ executable,
and `unzip -t` passed for the archive. Its executable imports Windows
system libraries and did not import a MinGW runtime DLL.
The Windows DX12 and Vulkan rows above remain unverified pending
access to a Windows GPU desktop. The [Windows checklist](windows.md)
covers adapter probes, offscreen goldens, and windowed frame timing.

## Arch instancing and X_eTaL demos

On 2026-12-09, large12 (Arch Linux, kernel 7.3.4-arch1-2, GeForce
RTX 5060 Ti, NVIDIA 620.70.06) ran the pinned `xetal-xg` host on
Vulkan. The five headless host tests passed, including triangle,
transformations, instancing, maze, and in-place instance updates.
The rendered images matched the existing goldens within the suite's
tolerance. The tests exercised synthetic input and checked captured
frames where the demo exposes them.

The four demos also rendered in the Chrome Remote Desktop X11 session
on NVIDIA Vulkan. The triangle and cube drew frames, the instancing
demo accepted the 100,000-cube and partial-update controls, and the
maze accepted movement and the drag-mode toggle. All four exited on
`q`. A physical display was outside this run.

The offscreen benchmark ran on NVIDIA Vulkan, Mesa GL (llvmpipe), and
Mesa Vulkan (Lavapipe). At the same resolution, the GL adapter probe
listed NVIDIA, but benchmark device creation failed with
`Parent device is lost`. The direct GL triangle window selected
llvmpipe in this X11 session. See [the benchmark report](bench.md#arch-linux)
for the measured adapters, commands, and timings.
