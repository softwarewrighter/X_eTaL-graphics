# The benchmark lab

`xetal-gfx bench` draws a fixed set of cases and writes their numbers
beside a record of where they were made: the machine, GPU, driver,
backend, size, vsync, samples a pixel, and whether the screen was being
shared. Results are JSON files under `bench/results/`, one a run, so
runs from different machines and drivers can be laid side by side.

## The cases

| Case | What a frame draws |
| ---- | ------------------ |
| triangle | the colored triangle |
| cube | the lit cube, turning |
| maze | the maze from its start, walls and sprites |
| instancing-N-every | the field of N cubes (100, 1,000, 10,000, 100,000), every row computed and sent |
| instancing-N-tenth | the same field, a tenth of the rows sent a frame (a different tenth each frame) |
| rooms-N | the rooms from their start, under the sky, with N moving point lights (16, 256, 1,024) and the braziers', fire and the fountain moving; the lights' cluster lists made and sent each frame; the sun and the 2 braziers' lights casting shadows (3 + 12 depth passes a frame); drawn in HDR and finished (ambient occlusion, bloom, tonemapping: 13 passes) |
| rooms-256-unshadowed | the same with 256 moving lights and no shadows (the sun dimmed instead): what the shadows cost |
| rooms-256-unfinished | the same with 256 moving lights, shadowed, drawn in HDR but copied as drawn: what finishing costs |

The field is the instancing demo's: each cube's row (place, turn,
size, color) is computed on the CPU each frame and copied to the GPU,
then the whole field is one draw call.

## Running it

```
just bench                     # the platform's own backend, offscreen
just bench metal               # macOS
just bench kk                  # macOS: Vulkan through KosmicKrisp
just bench mvk                 # macOS: Vulkan through MoltenVK
just bench vulkan              # Linux (or Windows)
just bench gl                  # Linux: OpenGL
just bench lavapipe            # Linux: Mesa's Vulkan software driver
just bench metal window        # each case shown in a window instead
just bench metal offscreen --only 100000   # some cases (by name)
just bench-xtl metal           # the field's cases from X_eTaL
```

Each run prints a line a case and writes
`bench/results/STAMP-HOST-DRIVER-MODE.json`. `xetal-gfx bench --help`
lists the options (`--size`, `--frames`, `--seconds`, `--only`,
`--screen-shared`, `--out`).

There are three ways a case is run, and their numbers mean different
things:

- **offscreen** (Rust): each frame is drawn into a 960x720 picture and
  the GPU is waited for before the next frame, so a frame's time is
  the CPU's work and the GPU's together, start to finish. 10 frames
  are drawn first and not measured; then 120 are.
- **window** (Rust): each case runs as `xetal-gfx demo` with vsync off
  for 3 seconds, and its report is read back. This is what a person
  sees, so it depends on the display and on anything else on the
  screen: compare window runs only when the screen was not shared
  (`screen_shared` in the file; on macOS it is detected).
- **xtl**: `bench/bench.xtl` through `xetal-xg` computes the field's
  rows in X_eTaL every frame and sends them over the bridge, drawing
  offscreen at 960x720. Its frames are timed together (120, or 30 at
  100,000 cubes) and the GPU is waited for once at the end, so the
  CPU's work for one frame overlaps the GPU's for the last; there are
  no percentiles.

### On Linux (Arch)

Install the Rust toolchain with rustup (the version is pinned in
`rust-toolchain.toml`), `just`, `git`, `python`, the Vulkan loader and
a driver: `pacman -S vulkan-icd-loader nvidia-utils` (or
`vulkan-radeon`, `vulkan-intel`), plus `vulkan-swrast` for lavapipe and
`mesa` for OpenGL. Then:

```
git clone https://github.com/softwarewrighter/X_eTaL-graphics.git
cd X_eTaL-graphics
just test                      # every test (GPU tests skip without an adapter)
just bench vulkan
just bench gl
just bench lavapipe
just bench-xtl vulkan          # clones X_eTaL and X_eTaL-extensions at their pins into work/
```

## The JSON

```
{
  "schema": 1,
  "environment": { "host", "os", "arch", "gpu", "driver", "driver_info",
                   "backend", "mode", "width", "height", "vsync",
                   "samples", "screen_shared", "runner", "commit" },
  "results": [ { "case", "scene", "count", "rows", "frames", "fps",
                 "mean_ms", "p50_ms", "p99_ms", "low_1pct_fps",
                 "draw_calls_per_frame", "bytes_uploaded_per_frame" } ]
}
```

`runner` is `rust` or `x_etal`; `commit` is the commit xetal-gfx was
built from. Times are milliseconds a frame.

## What was found

### The rooms finished (2026-12-13)

super.local, as below (bench/results/20261214T03*, the rooms cases
only; mean ms a frame).

| Case | Metal | Vulkan, KosmicKrisp | Vulkan, MoltenVK | Bytes a frame |
| ---- | ----: | ----: | ----: | ----: |
| rooms-16 | 3.49 | 3.69 | 3.90 | 58,529 |
| rooms-256 | 4.81 | 5.44 | 5.23 | 292,282 |
| rooms-1024 | 8.46 | 10.23 | 8.79 | 1,038,569 |
| rooms-256-unshadowed | 3.39 | 4.15 | 4.31 | 287,674 |
| rooms-256-unfinished | 3.49 | 3.95 | 3.54 | 292,138 |

- Finishing a 960x720 frame costs about 1.3 ms on Metal, 1.5 ms on
  KosmicKrisp and 1.7 ms on MoltenVK (rooms-256 against
  rooms-256-unfinished): ambient occlusion (16 samples a pixel, at
  full size), bloom (6 levels down, 5 up) and the tonemapping.
  Drawing in HDR and copying costs little: rooms-256-unfinished is
  within a few tenths of a millisecond of the last rooms-256 (below).
  The ambient occlusion at half size is where to look first if the
  cost matters.
- What is sent grows by 144 bytes a frame: the occlusion's matrices.

### The rooms with shadows (2026-12-12)

super.local, as below (bench/results/20261213T03*, the rooms cases
only; mean ms a frame).

| Case | Metal | Vulkan, KosmicKrisp | Vulkan, MoltenVK | Bytes a frame |
| ---- | ----: | ----: | ----: | ----: |
| rooms-16 | 2.14 | 2.22 | 2.30 | 58,385 |
| rooms-256 | 3.65 | 3.98 | 3.61 | 292,138 |
| rooms-1024 | 7.43 | 8.72 | 7.08 | 1,038,425 |
| rooms-256-unshadowed | 2.24 | 2.63 | 2.69 | 287,530 |

- Shadows cost about 1.4 ms a frame on Metal and KosmicKrisp and
  0.9 ms on MoltenVK (rooms-256 against rooms-256-unshadowed): 15
  depth passes (the sun's 3 cascades, 6 faces for each of 2 lights),
  each drawing the rooms' 8 sets. The cost does not grow with the
  moving lights, which do not cast.
- What is sent grows by about 4.6 KB a frame: the layers' matrices.

### The rooms (2026-12-10)

super.local, 960x720, 4 samples a pixel, offscreen (Rust; mean ms a
frame, each waited for). The rest of the cases were run too; their
numbers are in the JSON beside these (bench/results/20261210T*).

| Case | Metal | Vulkan, KosmicKrisp | Vulkan, MoltenVK | Bytes a frame |
| ---- | ----: | ----: | ----: | ----: |
| rooms-16 | 1.17 | 1.14 | 1.76 | 53,537 |
| rooms-256 | 2.73 | 2.64 | 2.96 | 287,290 |
| rooms-1024 | 6.40 | 6.86 | 6.32 | 1,033,576 |

- 1,024 moving lights still draw at about 150 frames a second on all
  three drivers; 64 times the lights cost about 5.5 times the frame.
- Most of what is sent is the clusters' light lists, made on the CPU
  each frame (16 x 9 x 24 clusters); at 1,024 lights that is about
  1 MB a frame. Making the lists on the GPU (a compute pass) is where
  to look if more lights are wanted.

### The field and the first scenes (2026-12-05)

super.local (Mac Studio, Apple M1 Ultra, macOS 27.2), 2026-12-05,
commit 02364e2, 960x720, 4 samples a pixel. The screen was being shared
during these runs; the offscreen numbers do not draw to the screen.

### Offscreen, by driver (Rust; mean ms a frame, each waited for)

| Case | Metal | Vulkan, KosmicKrisp | Vulkan, MoltenVK | Bytes a frame |
| ---- | ----: | ----: | ----: | ----: |
| triangle | 0.38 | 0.31 | 0.24 | 0 |
| cube | 0.53 | 0.39 | 0.27 | 192 |
| maze | 0.49 | 0.41 | 0.39 | 384 |
| instancing-100-every | 0.53 | 0.39 | 0.36 | 3,392 |
| instancing-100-tenth | 0.46 | 0.38 | 0.41 | 512 |
| instancing-1000-every | 0.44 | 0.36 | 0.38 | 32,192 |
| instancing-1000-tenth | 0.39 | 0.38 | 0.37 | 3,392 |
| instancing-10000-every | 0.60 | 0.47 | 0.64 | 320,192 |
| instancing-10000-tenth | 0.47 | 0.43 | 0.55 | 32,192 |
| instancing-100000-every | 2.14 | 1.69 | 2.27 | 3,200,192 |
| instancing-100000-tenth | 1.02 | 0.90 | 1.41 | 320,192 |

- Up to 10,000 cubes every frame takes under 0.65 ms on all three
  drivers: most of it is the cost of submitting a frame and waiting
  for it, not the drawing.
- At 100,000 cubes the frame is 1 to 2.3 ms, and sending a tenth of
  the rows roughly halves it: the CPU computing and copying 3.2 MB is
  the larger part.
- Vulkan through KosmicKrisp is the fastest at every field size here,
  about a fifth faster than wgpu's Metal backend at 100,000 cubes.
  MoltenVK is fastest for the smallest scenes and slowest for the
  largest field.

### From X_eTaL against Rust (offscreen, mean ms a frame)

| Case | Rust, Metal | X_eTaL, Metal | X_eTaL, KosmicKrisp |
| ---- | ----: | ----: | ----: |
| instancing-100-every | 0.53 | 0.39 | 0.40 |
| instancing-100-tenth | 0.46 | 0.18 | 0.18 |
| instancing-1000-every | 0.44 | 2.46 | 2.43 |
| instancing-1000-tenth | 0.39 | 0.37 | 0.36 |
| instancing-10000-every | 0.60 | 26.68 | 26.53 |
| instancing-10000-tenth | 0.47 | 2.69 | 2.64 |
| instancing-100000-every | 2.14 | 283.40 | 286.60 |
| instancing-100000-tenth | 1.02 | 27.86 | 27.46 |

- At 100 cubes X_eTaL is not slower: it waits for the GPU once for all
  its frames, where the Rust run waits every frame.
- From 1,000 cubes up the X_eTaL time grows with the rows sent, about
  2.7 microseconds a cube: computing the rows and sending them as text
  over the bridge (docs/bridge-cost.md), not the drawing, which is the
  same as Rust's. The driver makes no difference.
- So from X_eTaL at 60 frames a second (16.7 ms): 1,000 cubes moving
  every frame, 10,000 moving a tenth at a time; 100,000 need several
  frames even a tenth at a time.
- bench.xtl takes 26.7 ms a frame for 10,000 cubes every row, where the
  demo's own timing line showed 18.8 ms (docs/bridge-cost.md, before
  multisampling and fog); the difference is not yet explained.

### In a window (screen shared; not for comparing)

Every field case on Metal and on KosmicKrisp ran at 117 to 134 frames a
second whatever the count, with frame times alternating between about
1 and 17 ms: the window's frames are paced by the display and the
compositor, not by the drawing. Window runs need the screen unshared
(and preferably a display's refresh above what is being measured)
before they say anything about the backends.

## Arch Linux

On 2026-12-09, large12 (Arch Linux, kernel 7.3.4-arch1-2) ran the
offscreen suite at 960x720 with 4x MSAA, 10 warmup frames and 30
measured frames per case. The executable was built from `6611d8d`.
The Rust backends were measured in sequence.

- NVIDIA Vulkan used the GeForce RTX 5060 Ti and driver 620.70.06.
- GL used Mesa 26.2.7 llvmpipe with LLVM 23.1.4 and a surfaceless EGL
  display. The default GL adapter probe in the X11 session listed
  NVIDIA. Device creation for the benchmark failed with
  `Parent device is lost`, so the table contains Mesa GL results.
- Lavapipe used Mesa 26.3.1 with LLVM 23.1.5. Both Mesa runs
  rendered on the CPU.

```sh
VK_DRIVER_FILES=/usr/share/vulkan/icd.d/nvidia_icd.json just bench vulkan offscreen --frames 30
env -u DISPLAY EGL_PLATFORM=surfaceless LIBGL_ALWAYS_SOFTWARE=1 \
    __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json \
    just bench gl offscreen --frames 30
just bench lavapipe offscreen --frames 30
VK_DRIVER_FILES=/usr/share/vulkan/icd.d/nvidia_icd.json just bench-xtl vulkan
```

The X_eTaL host passed all five NVIDIA Vulkan headless golden tests.
The four demos also rendered in the Chrome Remote Desktop X11
session. Window verification and controls are recorded in
[Platforms](platforms.md#arch-instancing-and-x_etal-demos).

To reproduce the NVIDIA headless demo checks from the repository root:

```sh
just host build
VK_DRIVER_FILES=/usr/share/vulkan/icd.d/nvidia_icd.json \
    cargo test --manifest-path host/Cargo.toml --test demos -- --nocapture
```

### Arch results

Median milliseconds per frame for selected Rust cases. With 30
samples the p99 in the JSON is sensitive to individual frames.

| Case | NVIDIA Vulkan | Mesa GL | Lavapipe |
| ---- | ------------- | ------- | -------- |
| triangle | 0.084 | 2.898 | 3.212 |
| cube | 0.096 | 3.310 | 3.737 |
| maze | 0.120 | 7.425 | 8.521 |
| instancing-10000-every | 0.847 | 37.838 | 50.864 |
| instancing-100000-every | 4.917 | 211.502 | 214.659 |
| instancing-100000-tenth | 2.492 | 204.789 | 214.786 |

At 100,000 cubes, updating a tenth of the rows reduced the NVIDIA
Rust median from 4.92 to 2.49 ms, while its p99 rose from
5.60 to 38.89 ms in this sample. The X_eTaL run averaged
715.9 ms with every row and 63.8 ms with a tenth. That run
includes transform generation and the bridge, and waits for the
GPU once per case. The two runners measure different work.

Raw results for this host:

- [NVIDIA Vulkan](../bench/results/20261209T170116Z-large12-vulkan-offscreen.json)
- [Mesa GL](../bench/results/20261209T170119Z-large12-gl-offscreen.json)
- [Lavapipe](../bench/results/20261209T170143Z-large12-lavapipe-offscreen.json)
- [X_eTaL over NVIDIA Vulkan](../bench/results/20261209T165436Z-large12-vulkan-xtl.json)

## Across both machines

Mean milliseconds a frame, offscreen at 960x720 with 4 samples a pixel,
from the JSON files above: super.local (Apple M1 Ultra, 120 frames a
case, commit 02364e2) and large12 (NVIDIA GeForce RTX 5060 Ti, 30
frames a case, commit 6611d8d). The software drivers are Mesa's
llvmpipe, on large12's CPU.

| Case | Metal | KosmicKrisp | MoltenVK | NVIDIA Vulkan | Mesa GL (llvmpipe) | Lavapipe |
| ---- | ----: | ----: | ----: | ----: | ----: | ----: |
| triangle | 0.38 | 0.31 | 0.24 | 0.10 | 2.95 | 3.24 |
| cube | 0.53 | 0.39 | 0.27 | 0.11 | 3.38 | 3.77 |
| maze | 0.49 | 0.41 | 0.39 | 0.12 | 7.52 | 8.63 |
| instancing-1000-every | 0.44 | 0.36 | 0.38 | 5.84 (median 5.07) | 8.49 | 9.64 |
| instancing-10000-every | 0.60 | 0.47 | 0.64 | 0.92 | 38.70 | 51.41 |
| instancing-10000-tenth | 0.47 | 0.43 | 0.55 | 0.29 | 37.03 | 52.04 |
| instancing-100000-every | 2.14 | 1.69 | 2.27 | 4.98 | 213.38 | 217.75 |
| instancing-100000-tenth | 1.02 | 0.90 | 1.41 | 8.50 (median 2.49) | 206.08 | 215.22 |

From X_eTaL (bench/bench.xtl, mean ms a frame):

| Case | Metal | KosmicKrisp | NVIDIA Vulkan |
| ---- | ----: | ----: | ----: |
| instancing-1000-every | 2.46 | 2.43 | 5.34 |
| instancing-10000-every | 26.68 | 26.53 | 62.27 |
| instancing-10000-tenth | 2.69 | 2.64 | 5.75 |
| instancing-100000-every | 283.40 | 286.60 | 715.91 |
| instancing-100000-tenth | 27.86 | 27.46 | 63.76 |

What the two machines say together:

- **Submitting a frame and waiting for it** costs about 0.1 ms on
  NVIDIA and 0.24 to 0.38 ms on the M1 Ultra; small scenes are that
  cost and little else.
- **Large fields are the CPU's work, not the GPU's.** At 100,000 cubes
  every row, large12 takes 4.98 ms from Rust and 716 ms from X_eTaL,
  2.3 to 2.9 times super.local's figures on every driver. Drawing is
  one call either way; computing 100,000 rows and copying 3.2 MB (from
  X_eTaL also sending them as text) is the frame, and it runs on the
  CPU. The environment does not yet record the CPU, so the two
  machines' CPUs cannot be compared from the files (a follow-up).
- **From X_eTaL, the driver makes no difference.** About 2.7
  microseconds a cube sent on the M1 Ultra, about 6 to 7 on large12:
  the bridge and the computing of rows, as docs/bridge-cost.md found.
- **Software drivers** draw the same pictures (the goldens pass on
  lavapipe) at 3 ms a small frame and about 215 ms at 100,000 cubes:
  for checking, not for playing.
- **KosmicKrisp is the fastest macOS driver** for the field; MoltenVK
  for the smallest scenes.

Open questions, kept for later runs:

- NVIDIA's instancing-1000-every (5.84 ms) is slower than its 10,000
  (0.92 ms), and its 100,000-tenth mean (8.5 ms) sits far above its
  median (2.49 ms): single slow frames in 30-frame runs. A rerun with
  120 frames would say whether they are real.
- GL on the NVIDIA adapter failed to create a device (`Parent device
  is lost`); the GL column is llvmpipe.
- Window runs on super.local were made with the screen shared and are
  paced by the display; they need a rerun at the machine.
- bench.xtl's 26.7 ms at 10,000 cubes every row against the demo's
  18.8 ms (above) is not yet explained.
