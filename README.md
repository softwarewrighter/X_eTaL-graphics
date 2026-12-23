<p align="center">
  <img src="images/xetal-logo-violet.png" alt="X_eTaL: X underlined, a raised e, T, a raised a, L" width="121">
</p>

<p align="center">
  <b><a href="https://softwarewrighter.github.io/X_eTaL-graphics/">Try it live in your browser</a></b>
  -- the native demos drawn by this renderer through WebGPU: the rooms with
  their lights, shadows and bloom, walked through; the maze; 100,000 cubes
  (current Chrome or Edge, Safari 26 or later)
</p>

<p align="center">
  <a href="https://softwarewrighter.github.io/X_eTaL-graphics/"><img src="images/live-demo.png" alt="The live demo in Chrome: the rooms drawn through WebGPU, a corridor of gray and red walls between golden pillars lit by colored moving lights, a brazier burning at its end; the scene buttons above, the keys and a frame timing line below" width="640"></a>
</p>

# X_eTaL graphics

<p align="center">
  <img src="images/demo-triangle-metal.png" alt="The triangle demo on Metal: a triangle shading from red at the top to green and blue at the base, on a dark background" width="480">
  <br>
  <code>xetal-gfx demo triangle</code> on Metal (Apple M1 Ultra), captured from the window with <code>--capture</code>
</p>

Portable GPU graphics for [X_eTaL](https://github.com/softwarewrighter/X_eTaL),
the eXperimental Extensible Typed Array Language: a small Rust
renderer on [wgpu](https://wgpu.rs) with WGSL shaders, so an X_eTaL
program can describe a scene as arrays and have it drawn on Metal,
Vulkan, Direct3D 12 or WebGPU -- without adding graphics to the
language itself.

## Start here

```sh
git clone https://github.com/softwarewrighter/X_eTaL-graphics
cd X_eTaL-graphics
cargo build --workspace
just backends                   # the backends this platform offers, the selected one marked
just backends vulkan            # select one: an unavailable backend is an error, never a fallback
just info                       # the selected backend's adapters: driver, features, limits, profile
./target/debug/xetal-gfx info --json      # the same as JSON (schema 1)
just render triangle work/triangle.png    # render offscreen, no window, to a PNG
./target/debug/xetal-gfx render cube --angle 60 --out work/cube.png   # the lit cube at 60 degrees
just demo triangle              # the triangle in a window, frame timing each second (Escape quits)
just demo cube                  # a turning, lit cube with a depth buffer
just demo cube metal off        # vsync off: as many frames as the GPU can draw
just demo walk                  # walk through a small textured level: WASD or arrows, the mouse looks (click to grab)
just demo maze                  # a maze from levels/maze.map; walls stop you
just xg demos/04-maze.xtl       # the same maze written in X_eTaL (clones X_eTaL at its pin into work/ first)
just demo rooms                 # rooms from glTF under a sky, many moving lights, shadows, HDR, fire, a fountain: keys 1 to 4, h, f
just xg demos/05-rooms.xtl      # the same rooms driven from X_eTaL
just demo instancing            # 100 to 100,000 moving cubes in one draw: keys 1 to 4, m
just xg demos/03-instancing.xtl # the same field computed in X_eTaL
just xg demos/08-animation.xtl  # a rigid goblin and a skinned one, posed alike every frame
just demo-kk cube off           # macOS: the cube on Vulkan via KosmicKrisp (just demo-mvk: MoltenVK)
just bench metal                # the benchmark lab: fixed cases, JSON under bench/results/ (docs/bench.md)
./target/debug/xetal-gfx backends --all   # every platform's backends
just test                       # unit tests
just gate                       # everything: fmt, clippy, tests, goldens, other targets, docs
```

([`just`](https://github.com/casey/just) runs the recipes; `just`
alone lists them.) What has been run where, platform by platform:
[docs/platforms.md](docs/platforms.md).

## A tour

Real output on an M1 Ultra Mac Studio (macOS 27.2.1), debug build
unless the command says release.

The backends this platform offers, and the one `auto` selects:

```
$ xetal-gfx backends
macos: metal (primary, selected), vulkan
```

The selected backend's adapter, its driver, and the profile its
features and limits earn:

```
$ xetal-gfx info
platform: macos
backend: metal (requested auto)
adapter 0: Apple M1 Ultra
  backend: metal
  device type: integrated
  driver: (not reported)
  ...
  profile: G3 (backend-specific experiments)
```

On macOS, Vulkan runs over Metal; `info` says which driver each
adapter runs on (Homebrew's `mesa` and `molten-vk` installed):

```
$ xetal-gfx --backend vulkan info | grep -E '^adapter|identified|profile'
adapter 0: Apple M1 Ultra
  identified driver: KosmicKrisp (Mesa's Vulkan over Metal)
  profile: G2 (advanced desktop)
adapter 1: llvmpipe (LLVM 23.1.6, 128 bits)
  identified driver: llvmpipe (Mesa's CPU rasterizer, no GPU)
  profile: G1 (portable modern)
adapter 2: Apple M1 Ultra
  identified driver: MoltenVK (Khronos' Vulkan portability layer over Metal)
  profile: G2 (advanced desktop)
```

A backend the platform does not offer is an error, never a fallback
(exit code 2):

```
$ xetal-gfx --backend dx12 info
xetal-gfx: backend 'dx12' is not available on macos (available: metal, vulkan)
```

A scene rendered without a window:

```
$ xetal-gfx render cube --angle 60 --out work/cube.png
wrote work/cube.png (cube, 512x512, metal)
```

The cube in a window, one line of timing a second and a summary
(release build, 960x720, vsync on, 60 Hz display; this run had a
Screen Sharing session connected, which paces frames irregularly, so
the mean is not the display's 16.7 ms):

<p align="center">
  <img src="images/demo-cube-metal.png" alt="The cube demo on Metal: a cube lit from above, its top face green, its left face teal and its right face blue, on a dark background" width="480">
</p>

```
$ xetal-gfx demo cube --seconds 6 --capture work/cube.png
cube on metal (Apple M1 Ultra, driver not reported), vsync on, 960x720 Bgra8UnormSrgb; Escape or close the window to quit
captured work/cube.png (960x720, the presented frame)
summary: 72.9 fps | mean 13.72 ms | p50 16.53 ms | p99 19.25 ms | 1% low 41.8 fps | 267 frames | 1.0 draws/frame | 128 B/frame uploaded
```

The walk scene is a small textured level seen through a first-person
camera. WASD or the arrow keys move (Space and Shift rise and sink),
and the mouse looks around once a click grabs the cursor; Escape
releases the cursor, and a second Escape quits. Movement is per
second, not per frame, so it is the same speed at any frame rate.

<p align="center">
  <img src="images/walk-metal.png" alt="The walk scene on Metal: a first-person view across a tiled floor between two stone pillars, toward a stone platform, more pillars and a brick wall with a gap, under a dark sky" width="640">
  <br>
  <code>xetal-gfx render walk --size 960x540 --out images/walk-metal.png</code> on Metal
</p>

The textures are original patterns made in code (graphics-image's
`Pattern`: brick, stone, planks, floor tiles, and plain white for
untextured surfaces), 64 texels a side, two meters to a repeat, laid
in world space so they line up from block to block. They are uploaded
as one array texture with every mipmap level, averaged in linear light
so distant surfaces do not darken. `--filter nearest` shows square
texels, as the early first-person games did; the default, `linear`,
is smooth.

```
$ xetal-gfx demo walk --filter nearest
$ xetal-gfx render walk --filter nearest --out work/walk.png
```

The maze scene is a level built from a grid, as the early first-person
games built theirs: a map text (`levels/maze.map`, an original maze)
with one character a cell: `.` open, `,` open and dark, `#` brick, `S`
stone, `P` planks, `T` tiles, `l` a lamp, `b` a barrel, `p` a plant,
and one start facing north, east, south or west (`^ > v <`). Each cell
is 2 meters, walls 2.5 meters high; only the wall faces that face an
open cell are built, into one mesh. Walls stop you and let you slide
along them. Fog fades distant walls into the dark, and the sprites
(original pictures drawn in code) stand upright and turn to face you,
as in the early games, all of them in one instanced draw.

<p align="center">
  <img src="images/demo-maze-metal.png" alt="The maze demo on Metal: a brick corridor with a tiled floor and a dark stone ceiling fading into fog, a lamp standing in the distance" width="480">
</p>

```
$ xetal-gfx demo maze --seconds 3 --capture work/maze.png
maze on metal (Apple M1 Ultra, driver not reported), vsync on, 960x720 Bgra8UnormSrgb; WASD or arrows move, Space and Shift rise and sink, the mouse looks; click to grab the cursor, Escape releases it, Escape again quits
captured work/maze.png (960x720, the presented frame)
summary: 58.9 fps | mean 16.99 ms | p50 16.61 ms | p99 20.83 ms | 1% low 2.8 fps | 170 frames | 2.0 draws/frame | 384 B/frame uploaded
```

The instancing scene draws a field of cubes, each bobbing and turning,
in one draw call: a row of numbers a cube (where, which way, how big,
what color) in one buffer, rewritten each frame. Keys 1 to 4 pick 100,
1,000, 10,000 or 100,000 cubes; m switches between rewriting every row
a frame and a tenth of them (a different tenth each frame), the way a
program sends only what moved. From 10,000 cubes up the far ones are
about a pixel apart, so they fade into a fog instead of shimmering;
every scene draws with 4 samples a pixel (multisampling), which smooths
the edges.

<p align="center">
  <img src="images/demo-instancing-metal.png" alt="The instancing demo on Metal: a field of a thousand small cubes, colored from green at the front left through red to blue at the back, rising and falling in a wave" width="480">
</p>

```
$ xetal-gfx demo instancing --vsync off --seconds 3 --capture work/instancing-window.png
captured work/instancing-window.png (960x720, the presented frame)
summary: 119.8 fps | mean 8.35 ms | p50 8.79 ms | p99 18.13 ms | 1% low 53.5 fps | 345 frames | 1.0 draws/frame | 32192 B/frame uploaded
```

What has been verified on which platform, backend and driver:
[docs/platforms.md](docs/platforms.md#verified-results-matrix).

## What this is

**X_eTaL computes the scene; Rust and the GPU draw it.** An army of
ten thousand soldiers is a few arrays -- positions, angles, meshes --
computed by X_eTaL and handed to the renderer, which uploads them and
draws each mesh once, instanced. The GPU never needs to know which
soldier is which; the game stays in X_eTaL.

The renderer is wgpu, one Rust code base for every platform. Shaders
are WGSL. Programs reach the renderer through the native extension
mechanism of [X_eTaL-extensions](https://github.com/softwarewrighter/X_eTaL-extensions):
a fixed set of statically typed operations over scalars, arrays and
tuples, so the type checker sees every call and the base language
gains no graphics types or syntax.

## The live demo

[The live page](https://softwarewrighter.github.io/X_eTaL-graphics/)
draws the native demos' scenes -- the triangle, the cube, the walk, the
maze, the instancing field and the rooms -- with the same Rust renderer
compiled to WebAssembly, through the browser's WebGPU (there is no
WebGL fallback: a browser without WebGPU says so). The buttons pick the
scene, and the address keeps it (`#rooms` opens the rooms). The keys
are the native demo's: in the walk, the maze and the rooms, click the
canvas to look with the mouse (Escape lets go) or drag on it, and WASD
or the arrows walk; in the instancing scene 1 to 4 pick 100 to 100,000
cubes and m sends a tenth of the rows a frame; in the rooms 1 to 4 pick
16 to 1,024 moving lights, h turns shadows off and on, f the finishing
(bloom, ambient occlusion, tonemapping). The frame timing line is the
native demo's; the browser paces frames to the display. X_eTaL programs
do not run in the page: the scenes are drawn from Rust.

```sh
just pages          # build it into pages/ (trunk; commit pages/, and a push publishes it)
just check-pages    # check pages/ in headless Chrome: every scene, the keys, the mouse
just serve-pages    # preview pages/ at http://127.0.0.1:8470/X_eTaL-graphics/
```

## Platforms

| Platform             | Primary backend | Also                                  |
| -------------------- | --------------- | ------------------------------------- |
| macOS, Apple Silicon | Metal           | Vulkan over Metal (KosmicKrisp)       |
| Linux                | Vulkan          | OpenGL                                |
| Windows              | Direct3D 12     | Vulkan, OpenGL                        |
| Android              | Vulkan          | OpenGL ES                             |
| Browser              | WebGPU          |                                       |

`--backend` (or `XETAL_GFX_BACKEND`) chooses one: `auto` (the
platform's primary), `metal`, `vulkan`, `dx12`, `gl` or `webgpu`.
Asking for one the platform does not offer is an error that lists the
ones it does. iPhone and iPad are not targets.

From Arch Linux, `just build-windows` packages the x86-64 Windows CLI.
See the [Windows build and verification guide](docs/windows.md).

On Apple Silicon, `--backend vulkan` runs Vulkan through KosmicKrisp,
a conformant Vulkan 1.4 driver layered over Metal, so the same scene
can be compared on native Metal and on Vulkan over Metal on the same
GPU (and with MoltenVK, the older Vulkan-over-Metal layer).
`xetal-gfx --backend vulkan info` says which driver each adapter runs
on.

## Capability profiles

`xetal-gfx info` classifies each adapter from its features and limits
(never from its name) into a profile a program can require:

| Profile | Meaning | Needs |
| ------- | ------- | ----- |
| G0 | compatibility | less than G1 |
| G1 | portable modern | compute, WebGPU compliance, WebGPU's default limits |
| G2 | advanced desktop | G1 plus indirect-first-instance, timestamp queries, 16384 textures, 1 GiB buffers |
| G3 | backend-specific experiments | G2 plus ray queries or mesh shaders |

Exit codes: 0 success, 2 a backend this platform does not offer (or a
usage error), 3 no adapter for the backend (no driver, or the GPU is
unsupported).

## Frame timing

`xetal-gfx demo SCENE` prints one line a second and a summary when it
quits:

```
120.0 fps | mean 8.33 ms | p50 8.33 ms | p99 8.61 ms | 1% low 113.2 fps | 120 frames | 1.0 draws/frame | 128 B/frame uploaded
```

The frame rate comes from the mean frame time; p50 and p99 are the
median and 99th-percentile frame times; the 1% low is the frame rate
over the slowest hundredth of frames, which shows stutter an average
hides. Draws per frame and bytes uploaded per frame are counted by
the renderer: the cube uploads its camera (two 4x4 matrices, 128
bytes) each frame and draws once. `--json-metrics FILE` writes the
run's numbers with the scene, backend, adapter, driver, vsync and size as
JSON (schema 1), for comparing runs. `--vsync off` draws without waiting for the display, measuring
the renderer rather than the refresh rate. `--seconds N` quits after N
seconds. `--capture FILE.png` saves the frame the window presented,
after a second of drawing (the copy stalls that one frame, so measure
without it). While the window cannot be seen (minimized, covered, or the
screen locked) drawing pauses instead of spinning, and the demo says
so.

## The benchmark lab

`just bench DRIVER` draws fixed cases (the triangle, the cube, the maze
and a field of 100 to 100,000 moving cubes, every row or a tenth sent a
frame) and writes the numbers with the machine, GPU, driver, size and
samples as JSON under `bench/results/`; `just bench-xtl DRIVER` runs
the field's cases from X_eTaL. [docs/bench.md](docs/bench.md) says how
to run it on macOS and Linux and what was found, in short (mean ms a
frame offscreen at 960x720):

| | Metal (M1 Ultra) | KosmicKrisp (M1 Ultra) | NVIDIA Vulkan (RTX 5060 Ti) | lavapipe (CPU) |
| --- | ---: | ---: | ---: | ---: |
| the cube | 0.53 | 0.39 | 0.11 | 3.77 |
| 10,000 moving cubes | 0.60 | 0.47 | 0.92 | 51.41 |
| 100,000 moving cubes | 2.14 | 1.69 | 4.98 | 217.75 |
| 10,000 cubes from X_eTaL | 26.68 | 26.53 | 62.27 | -- |

A field is one draw; its frame is the CPU computing and copying the
rows (from X_eTaL also sending them over the text bridge), so moving
many instances from X_eTaL means sending only those that moved.

## Testing what is drawn

Rendering is tested without a window: each scene is drawn into an
offscreen texture, read back and compared with a committed PNG in
`tests/golden/`, pixel by pixel, under a tolerance (a small difference
per color channel, and a budget of differing pixels for edges that
rasterize differently). On a mismatch the rendered image and a diff
(differing pixels in red) are written to `work/golden/`. After an
intended change, `just bless` rewrites the goldens from this machine's
renders; review them before committing. `NAME.png` is shared by every
backend; `NAME.BACKEND.png` (for example `triangle.gl.png`) overrides
it for one backend family when its rasterization differs beyond the
tolerance. A machine with no GPU adapter skips these tests with a
message.

## Building for each platform

- **macOS**: `cargo build --workspace`; Metal needs nothing more.
  For Vulkan: `brew install vulkan-loader mesa` (KosmicKrisp, macOS
  26 and later) and, to compare, `molten-vk`. xetal-gfx finds
  Homebrew's loader by itself; `just demo-kk cube` and
  `just demo-mvk cube` pick one driver when both are installed.
- **Linux**: install the Vulkan loader and your GPU's Vulkan driver
  (on Arch: `vulkan-icd-loader` and `nvidia-utils`, `vulkan-radeon` or
  `vulkan-intel`), then `cargo build --workspace`.
- **Windows (from Arch Linux)**: `just build-windows` cross-builds
  `xetal-gfx.exe` with MinGW and packages it as a ZIP; it has not yet
  been run on a Windows GPU ([docs/windows.md](docs/windows.md) is the
  checklist). Android is not built yet.
- **Every target from one host**: `just check-targets` runs
  `cargo check` for macOS, Linux, Windows and Android, installing the
  Rust targets with rustup as needed.

[docs/platforms.md](docs/platforms.md) has the details and what was
verified on which machine.

## Repository layout

```
crates/graphics-arrays   X_eTaL's arrays checked: meshes, levels, instance rows (no GPU)
crates/graphics-bench    the benchmark lab: cases, environment, offscreen and window runs
crates/graphics-camera   the cube's view, the first-person eye, the shaders' uniforms (glam; no GPU)
crates/graphics-controls a window's keys held and mouse dragged, as numbers (no GPU)
crates/graphics-play     what the live page's keys and mouse do: walking, looking, the scenes' keys (no GPU)
crates/graphics-core     backends, platforms, profiles, errors (no GPU)
crates/graphics-driver   which Vulkan driver an adapter runs on (no GPU)
crates/graphics-ids      resource ids for X_eTaL: kind and generation in an Int (no GPU)
crates/graphics-image    sizes, row padding, image comparison, PNG goldens (no GPU)
crates/graphics-instanced instances of a lit mesh in one draw, rows changed in place
crates/graphics-math     meshes, grids and levels (glam; no GPU)
crates/graphics-metrics  frame timing, counters, JSON reports (no GPU)
crates/graphics-ops      the operations X_eTaL drives: arrays in, checked Int ids back
crates/graphics-platform per-platform window, event loop and driver setup
crates/graphics-probe    adapters, features and limits as wgpu reports them
crates/graphics-scene    scene names, their per-frame parameters, texture filters
crates/graphics-scenes   each scene's pipeline, buffers and shader
crates/graphics-size     an image size in pixels (no GPU)
crates/graphics-targets  what a pass draws into: 4 samples a pixel, resolved
crates/graphics-tree     node trees: parts carried by their parents, posed by rows or joint angles (no GPU)
crates/graphics-gltf     glTF 2.0 binaries read into meshes, texture maps, skins and a node tree (no GPU)
crates/graphics-gltf-maps a glTF material's texture maps: images decoded, scale and strength applied (no GPU)
crates/graphics-gltf-write the GLB fixtures the tests load, written by code
crates/graphics-skin     skins: joints, inverse binds, weights; skinning on the CPU as the reference (no GPU)
crates/graphics-skinning skinning on the GPU: a compute pass writes a skinned mesh's posed vertices
crates/graphics-maps     a glTF material's texture maps on the GPU, with their mipmaps
crates/graphics-rigs     node trees on the GPU: loaded from glTF (skinned meshes too), found by name
crates/graphics-draw     a frame's things: their uniforms, the order they are drawn in
crates/graphics-clusters point lights and clustered shading's light lists (no GPU)
crates/graphics-lights   a frame's point lights on the GPU, bound for every lit shader
crates/graphics-effects  the sky, and sprays of particles worked out for any time
crates/graphics-stage    lights, skies and sprays as the operations keep them
crates/graphics-rooms    the rooms scene's map, GLB writer, lights and sprays (no GPU)
crates/graphics-room-scene the rooms scene on the GPU (xetal-gfx demo rooms)
crates/graphics-cascades where shadows are drawn from: the sun's cascades, a light's faces (no GPU)
crates/graphics-shadows  the shadow passes: what casts, drawn depth only into the shadow maps
crates/graphics-environment light from all around: a sky made a map, blurred by roughness, its irradiance (no GPU)
crates/graphics-post     finishing a frame drawn in HDR: ambient occlusion, bloom, exposure, tonemapping
crates/graphics-wgpu     devices, surfaces, the renderer, readback
crates/graphics-demo     the window demos
crates/graphics-native   xetal-gfx, the command line
crates/graphics-web      the live demo: the native demos' scenes in a browser canvas (WebGPU)
extension/               the graphics package for X_eTaL (extension.toml, rust/: ABI V1 library, rust/input/: its windows' input, rust/state/: the open graphics, rust/trees/: its node trees)
host/                    xetal-xg: xetal-x with graphics linked in, serving its windows
demos/                   demos written in X_eTaL (run with xetal-xg)
web/                     the live page's HTML (trunk); pages/ is its build, published
shaders/wgsl/            WGSL shaders (validated by naga in the tests; lib/: shared lighting)
tests/golden/            golden images
tests/fixtures/          models the tests load (sculta/: try-3D-modelling-engines' GLBs; textured/: a GLB with every map; skinned/: a skinned tube and goblin; the last two written by graphics-gltf-write)
reg/                     reg-rs goldens for the command line
levels/                  grid maps (the maze); the rooms' map and the GLB made from it (just rooms-glb)
sagas/                   saga plans kept for later (just start-saga NAME)
scripts/                 the gate, target checks, goldens, CHANGES.md check
docs/                    platforms, design notes
```

## The graphics extension

`extension/` is the `graphics` package for X_eTaL programs: an
`extension.toml` and an ABI V1 library built with X_eTaL-extensions'
SDK. Its functions (`open`, `target`, `flat`, `mesh`, `grid`,
`sprites`, `instances`, `transforms`, `glow`, `camera`, `eye`, `fog`, `render`, `save`, `metrics`,
`release`, ...) take numbers and numeric arrays and return Int ids;
every mistake is an error with a message. Programs use them through
the facade `extension/lib/Graphics.xtl` (`"gx:" u_se< "Graphics"`,
then `gx:o_pen! "auto"`, `gx:t_arget! 640 480`, ...), whose comments
document each function. It builds on X_eTaL and
X_eTaL-extensions at the commits in `XETAL_COMMIT` and
`EXTENSIONS_COMMIT`, cloned into `work/`:

```
just pins             # clone both at their pinned commits into work/
just extension        # check and test the package (loaded both ways)
just extension build  # the shared library only
just xetal-x          # xetal-x, the host, from the pins (only on the extensions' own X_eTaL)
just repin-xetal      # move XETAL_COMMIT to X_eTaL's main (it may run ahead of the extensions' pin)
```

Many copies of one mesh go in one call and draw in one draw, a row
each (x y z, yaw, scale, red green blue); a frame then sends only the
rows that moved:

```
field := cube gx:i_nstances! rows      ## rows: an n by 8 matrix
_ := (field c_at 40) gx:r_ows! part    ## rows 40 onward (from 0) rewritten
```

A set may instead give each copy a full transform, 13 Floats a row:
x y z, a rotation as a quaternion (qx qy qz qw; 0 0 0 0 hides it),
scales along the mesh's x y z, red green blue. Each copy is scaled,
then turned, then moved, as glTF's nodes are, so one unit box makes
boxes of every size and tilt in one draw:

```
city := box gx:t_ransforms! rows       ## rows: an n by 13 matrix
```

Parts can also hang in a tree, each carried by its parent, as a rig or
a glTF scene is built. A tree is made once: a node a row of `nodes`
(a lit mesh id, or 0 for a node that only carries others, and its
parent, counted from 1, 0 for none), and a rest transform a node (13
Floats, as above), optionally followed by a joint (an axis and a pivot
in the node's frame, and the angle the part was built at). A frame
then poses it with one angle a joint, or with a local transform a
node; the renderer composes them, and draws once a mesh however many
nodes share it. The tests build try-3D-modelling-engines' robot arm this way:

```
arm := nodes gx:t_ree! rows            ## n by 2, and n by 13 or n by 20
_ := arm gx:p_ose! 30.0 55.0 -75.0 -45.0 20.0   ## an angle a joint
```

A parent's scale should be the same along every axis: a part turned
under a parent stretched unevenly would be sheared, which a transform
row cannot hold.

A glTF 2.0 binary (GLB) loads as such a tree: a node a glTF node, with
its name and rest transform, each mesh loaded once however many nodes
draw it, colored by its materials' base colors and glowing by their
emissive light. A program finds a node by name, changes its row of the
rest transforms and poses the tree by rows:

```
arm := gx:g_ltf! "robot_arm_rig.glb"
waist := arm gx:n_ode! "waist"         ## counted from 1, as parents are
rows := gx:r_est! arm                  ## n by 13: a local row a node
_ := arm gx:p_ose! rows                ## after changing the waist's row
```

Its materials' textures come with it, as maps: base color,
metal-roughness, emissive, normal (along glTF's tangents, or tangents
computed when the file has none) and occlusion, from the GLB's own PNG
and JPEG images through its first texture coordinates, each with its
mipmaps.

Its skins come with it too: a skinned mesh's vertices (JOINTS_0 and
WEIGHTS_0, up to four joints a vertex) follow its skin's joints, which
are nodes of the same tree, so the rows that pose a rigid rig pose a
skinned one the same way. Each frame a compute pass on the GPU blends
the joints' matrices (each joint's world transform times its inverse
bind matrix) for every vertex and writes the posed vertices where the
mesh is drawn from, so shadows, ambient occlusion and everything else
see the mesh posed. A skinned mesh is placed by its joints, not by its
node; its node's row still gives its color, and hiding the node hides
it. Skinning needs compute shaders (every backend here has them).

More than four joints a vertex, morph targets, animations stored in the
file, required extensions, a second set of texture coordinates, images
outside the GLB and a base color map with alpha are not supported yet:
such a file is refused with a message naming what it uses (animations
are ignored; a program poses the tree itself).

A lit mesh, grid or set of instances may have a material, as glTF's
metal-roughness: metallic and roughness, and an alpha below 1 for a
translucent thing (each 0 to 1). With one it is lit as glTF lights it
(a metal's color goes into its reflection; a smooth surface has a sharp
highlight); without, it keeps the plain diffuse lighting. Translucent
things are drawn after the opaque ones, the farthest first, whatever
order they are given in (a set's instances are not sorted among
themselves). Models from GLBs bring their materials with them.

```
_ := ball gx:m_aterial! 1.0 0.2        ## polished metal
_ := pane gx:m_aterial! 0.0 0.5 0.5    ## half-transparent
```

A lit mesh, grid or set of instances may give off light of its own (as
glTF's emissive color): added after the lighting and before the fog,
so it shows in the dark and fades with distance. A set made from a
glowing mesh starts with the mesh's glow, and a set's glow is times
each row's color, so one set of bars glows in many colors. Meshes may
have more than 65,536 vertices (indices are then 32-bit).

```
_ := lamp gx:g_low! 1.0 0.45 0.1       ## red green blue; 0 0 0 is none
```

A frame may be lit by a set of point lights (rows of x y z radius r
g b, each fading to nothing at its radius), listed among its items.
They are shaded by clustered forward shading: the view is cut into
16 by 9 tiles and 24 slices deep, each cluster lists the lights that
reach it, and a pixel shades with its cluster's lights only, so a
thousand lights cost little more than a few dozen. The set also says
how strong the sun is, and what casts shadows: the sun (over the 60
meters nearest the eye, in three cascades, each a depth map of a
slice of the view seen from the sun, nearer slices sharper) and up to
8 of its lights, the first ones (six depth maps each, one a direction
from the light). Everything opaque casts and receives them; edges are
softened over nine samples. Each light that casts costs six passes a
frame, so the few that matter cast and the many moving ones do not.
The light from all around is a white light of some strength (0.15
unless set; 0 for a night lit only by lamps), or a sky's: with
`gx:s_kylight!` things take the sky's colors from the way they face,
and reflect it, sharply when smooth and blurred when rough
(image-based lighting; the strength then says how much of it).
A sky is drawn behind everything (zenith, horizon and ground colors,
and the sun where the light comes from); a spray is an emitter of
particles (rate, life, speed, spread, gravity, size, color) worked out
for any time, drawn as soft spots added to what is behind.

```
lit := gx:l_ights! rows                ## n by 7: x y z radius r g b
_ := lit gx:r_elight! moved            ## new places each frame
_ := lit gx:s_hadows! 1.0 2.0          ## the sun casts, and the first 2 lights
sky := gx:s_ky! 0.12 0.25 0.6 0.6 0.7 0.82 0.3 0.27 0.24
_ := lit gx:s_kylight! sky             ## lit by the sky all around
_ := lit gx:a_mbient! 0.5              ## half its light
fire := gx:s_pray! 27.0 0.75 9.0 60.0 0.8 0.8 0.35 -1.5 0.18 1.0 0.45 0.12 0.7
_ := fire gx:a_t! seconds
_ := (picture c_at camera) gx:r_ender! rooms c_at lit c_at sky c_at fire
```

Frames are drawn in high dynamic range (half floats, so light may be
brighter than white) and copied to their target as drawn, unless the
target says how to finish them: ambient occlusion (corners and the
feet of things darkened, worked out from the frame's depth), bloom
(a halo about what is brightest, from the frame halved six times and
spread back), an exposure, and tonemapping (Khronos PBR Neutral:
colors up to about 0.8 stay as they were, and light past white rolls
off instead of clipping).

```
_ := picture gx:p_ost! 1.0 0.04 0.8    ## exposure, bloom, occlusion
```

### Windows: xetal-xg

A program draws into a native window with `gx:w_indow!`, which needs
`xetal-xg` (`host/`): X_eTaL-extensions' host `xetal-x` with the
graphics package linked in, so its windows are served on the main
thread. It runs programs exactly as `xetal-x` does (`--ext DIR` for
other packages, `--ext-list`) and always loads graphics.

```
"gx:" u_se< "Graphics"
b := gx:o_pen! "auto"
w := "Hello" gx:w_indow! 640 480       ## a window showing a target
t := gx:f_lat! 3 5 r_eshape 0 0.7 1 0 0  -0.7 -0.6 0 1 0  0.7 -0.6 0 0 1
v := gx:n_ext! w                       ## "frame", "key q", "close", ...
d := (w c_at 0) gx:r_ender! t          ## draw, shown in the window
```

`gx:n_ext!` returns the next event, or `frame` once a display refresh
after the last; drawing on every `frame` runs at the display's rate.
`gx:c_ontrols!` gives the mouse dragged and the keys held (w a s d,
space, shift, the arrows). Releasing the window's id closes it.

```
just xg FILE                              # run a program with xetal-xg
just host                                 # check and test it
XETAL_HEADLESS=1 XETAL_EVENTS="frame,key q" just xg FILE
                                          # no window: scripted events
XETAL_FRAMES=DIR just xg FILE             # save each frame as DIR/graphics-W-N.png
```

`host/tests/window-events.xtl` prints each event it receives.

### Demos in X_eTaL

`demos/` holds the demos written in X_eTaL, run with `xetal-xg`.

- `demos/01-triangle.xtl`: the triangle, drawn once offscreen and
  saved as `work/demos/01-triangle.png`, then in a window until it
  closes or q or Escape is pressed. Both pictures match the triangle
  golden (`host/tests/demos.rs` runs it headless).
- `demos/02-transformations.xtl`: a cube built in X_eTaL from each
  face's normal, sent once, then turned: the angle is computed in
  X_eTaL every frame and sent as a camera update, and each frame's
  draw calls and bytes uploaded are read back with `gx:m_etrics`.
  Saved at 30 degrees as `work/demos/02-transformations.png`, which
  matches the cube-30 golden.
- `demos/03-instancing.xtl`: the instancing scene's field computed in
  X_eTaL every frame and sent as instance rows (`gx:i_nstances!`,
  `gx:r_ows!`), keys 1 to 4 and m as in `xetal-gfx demo instancing`;
  every 60 frames it prints the time a frame took. The field at the
  start is saved as `work/demos/03-instancing.png`, which matches the
  instancing-1000 golden. What a frame costs from X_eTaL (Metal, the
  work alone): 1,000 cubes 2.5 ms sending every row, 10,000 cubes 18.8
  ms every row or 2.8 ms a tenth, 100,000 cubes about 250 ms every row
  or 28 ms a tenth ([docs/bridge-cost.md](docs/bridge-cost.md)).
- `demos/04-maze.xtl`: a first-person walk through `levels/maze.map`,
  which the program reads and turns into arrays itself (cell codes,
  light, sprites, the start), sent once. Drag to look, w a s d or the
  arrows to walk; walls stop you. A drag grabs the view (drag right and
  the scene follows, turning you left), as in panorama viewers; `i`
  switches to moving the camera (drag right turns right, as a game's
  mouse does) and back. `grab := 0` at the top of the file starts with
  the camera. Two views are saved in
  `work/demos/` and match the maze goldens. Run it from the
  repository's root (it reads `levels/maze.map` from there).
- `demos/05-rooms.xtl`: `levels/rooms.glb` loaded as a tree, under a
  sky, lit by the sun and moving point lights it works out each frame
  from the time (the same places `crates/graphics-rooms` works out);
  the sun and the braziers' lights cast shadows (the roofs keep the
  sun out of the rooms). Fire rises over the braziers and the
  fountain throws its water. Its frames are finished (a faint bloom,
  ambient occlusion, tonemapping). Drag to look, w a s d or
  the arrows to walk (walls, pillars and braziers stop you), 1 to 4
  for 16, 64, 256 or 1,024 moving lights. Two views at 2 seconds are
  saved in `work/demos/` and match the rooms goldens. Run it from the
  repository's root.
- `demos/08-animation.xtl`: two goblins side by side. On the left is
  try-3D-modelling-engines' rigid goblin, a node a part; on the right the same
  goblin is one skinned mesh a part (`tests/fixtures/skinned/goblin.glb`),
  moved by its joints on the GPU. Every frame the program works out its
  joints' turns about their pivots (the spine and neck sway, the left
  arm waves, the right knee bends) and poses both by the same rows: they
  move as one. Its start is saved as `work/demos/08-animation.png`,
  which matches the skinning-pair golden. Run it from the repository's
  root.

```
just xg demos/01-triangle.xtl
XETAL_HEADLESS=1 XETAL_EVENTS="frame,frame,key q" just xg demos/01-triangle.xtl
just xg demos/02-transformations.xtl
just xg demos/03-instancing.xtl
just xg demos/04-maze.xtl
just xg demos/05-rooms.xtl
just xg demos/08-animation.xtl
just bridge-cost                          # what the calls cost (docs/bridge-cost.md)
just bench-xtl metal                      # the benchmark's field cases from X_eTaL (docs/bench.md)
```

## Related repositories

- [X_eTaL](https://github.com/softwarewrighter/X_eTaL) -- the language
  ([live](https://softwarewrighter.github.io/X_eTaL/))
- [X_eTaL-extensions](https://github.com/softwarewrighter/X_eTaL-extensions) --
  native Rust extensions for X_eTaL, whose extension mechanism this
  repository uses
  ([demos](https://softwarewrighter.github.io/X_eTaL-extensions/))

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
