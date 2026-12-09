# What a frame's calls cost over the bridge

An X_eTaL program reaches graphics through the `ext:` text channel of
X_eTaL-extensions (its docs/bridge.md): every call is a round trip, and
every array crosses as text, its numbers formatted and parsed. This page
records what that costs for the calls a frame makes, beside the same
operations called from Rust, so the bridge's share is the difference.

Run it with `just bridge-cost` (release builds). It runs
`demos/bridge-cost.xtl` through `xetal-xg` with X_eTaL-extensions'
clock extension for timing (built in the pinned clone by
`scripts/clock.sh`), then graphics-ops' `ops_cost` example, which makes
the same calls from Rust. Everything is offscreen, so no display
pacing.

## Results

super.local (Mac Studio, M1 Ultra, macOS 27.2), Metal, 2026-12-03,
three runs each (the ranges are across runs); the placing rows rerun
2026-12-04, after placing sprites came to write them in place (below):

| What | From X_eTaL | From Rust | The bridge's share |
| ---- | ----------- | --------- | ------------------ |
| the smallest call (`gx:m_etrics @`, four Ints back) | 0.0096 to 0.0097 ms (103,000 to 105,000 calls a second) | under 0.0001 ms | all of it |
| a camera update (`gx:e_ye!`, five Floats out) | 0.017 ms | under 0.0001 ms | all of it |
| a draw (`gx:r_ender!`, a 16 by 12 grid and 20 sprites, 320 by 180) | 0.123 to 0.127 ms | 0.121 to 0.126 ms | none measurable |
| a maze frame (a camera update and a draw) | 0.098 to 0.102 ms | -- | -- |
| placing 1 sprite (`gx:p_lace!`, 3 Floats) | 0.023 to 0.024 ms (was 0.708 to 0.717) | 0.005 to 0.006 ms (was 0.758 to 0.764) | about 0.02 ms, a call |
| placing 10,000 sprites (30,000 Floats) | 4.56 to 4.60 ms (was 5.41 to 5.46) | 0.52 to 0.54 ms (was 1.26 to 1.31) | about 4.05 ms, about 7.4 million Floats a second |
| computing 10,000 places in X_eTaL (a 10,000 by 3 array) | 1.30 to 1.32 ms | -- | -- |

A draw's time is the CPU's: recording and submitting the frame, not
waiting for the GPU, which works on it in parallel. That is why a maze
frame (a camera update, then a draw) can measure less than a draw
alone: the difference is noise in when the GPU's work is waited for.

## Instances

Sets of cubes drawn instanced (`gx:i_nstances!` and `gx:r_ows!`,
graphics-ops `instances_create` and `instances_set`: 8 Floats a row,
x y z, yaw, scale, r g b), on Metal, 2026-12-04, three runs each
(typical figures; one run of every row from X_eTaL took 17 ms).

| 10,000 instances (80,000 Floats) | From X_eTaL | From Rust | The bridge's share |
| -------------------------------- | ----------- | --------- | ------------------ |
| compute the rows in X_eTaL | 3.0 ms | -- | -- |
| make the set | 12.0 ms | 0.45 ms | about 11.5 ms |
| set every row | 11.6 ms | 0.11 ms | about 11.5 ms, about 7 million Floats a second |
| set a tenth (1,000 rows) | 1.07 ms | 0.02 ms | about 1.05 ms |
| draw (the CPU's part) | 0.12 ms | 0.08 ms | none to speak of |

From Rust, at 1 and 100,000 (the `ops_cost` lines):

| Instances | make | set every row | set a tenth | draw |
| --------- | ---- | ------------- | ----------- | ---- |
| 1 | 0.32 ms | 0.004 ms | 0.004 ms | 0.09 ms |
| 100,000 (800,000 Floats) | 1.4 ms | 1.0 ms | 0.10 ms | 0.08 ms |

Making a set builds its pipeline (about 0.3 ms); a set writes the rows
in place, so its cost follows the rows written, and a draw is one call
whatever the count. Over the text bridge every row of 10,000 costs
about 11.6 ms of a 16.7 ms frame, a tenth about 1.1 ms: an X_eTaL
program moving many instances sends the rows that moved.

### Full transforms

Sets whose rows carry a full transform (`gx:t_ransforms!`, graphics-ops
`transforms_create`: 13 Floats a row, x y z, a quaternion, three
scales, r g b), on Metal, 2026-12-09, beside 8-Float rows measured in
the same run:

| 10,000 rows | 8 Floats, from X_eTaL | 13 Floats, from X_eTaL | 13 Floats, from Rust |
| ----------- | --------------------- | ---------------------- | -------------------- |
| make the set | 13.8 ms | 22.3 ms | 0.78 ms |
| set every row | 12.6 ms | 21.0 ms | 0.18 ms |
| set a tenth (1,000 rows) | 1.21 ms | 1.87 ms | 0.04 ms |
| draw (the CPU's part) | 0.14 ms | 0.13 ms | 0.09 ms |

A full row costs what its Floats cost: about 2.1 microseconds a row
from X_eTaL, against 1.26 for 8 Floats (about 6.2 million Floats a
second either way); the draw is the same one call. From Rust, 100,000
full rows set every row in 2.3 ms (1.1 ms at 8 Floats). A city of about
1,000 boxes made once from one unit-box mesh crosses in about 2 ms; a
moving one of that size, every box every frame, in about 2 ms a frame.

### A moving field, frame by frame

demos/03-instancing.xtl computes a field of cubes in X_eTaL each frame
(each bobbing and turning) and sends the rows, every one or a tenth
(a different tenth each frame). Its own report (`[]TS`, every 60
frames), headless so frames are not held to the display's rate, gives
the work a frame on Metal, 2026-12-04, two reports each:

| Cubes | every row a frame | a tenth a frame |
| ----- | ----------------- | --------------- |
| 100 | 0.4 ms | 0.24 ms |
| 1,000 | 2.5 ms | 0.43 ms |
| 10,000 | 18.8 ms | 2.8 ms |
| 100,000 | 220 to 290 ms | 28 ms |

At 60 Hz (16.7 ms a frame) an X_eTaL program keeps up with 1,000
cubes all moving, and with 10,000 moving a tenth at a time; 100,000
take about two frames even a tenth at a time. The same field from Rust
(`xetal-gfx demo instancing`) is held by the display: 60 fps at 1,000
cubes, 1 draw and 32,192 bytes a frame.

## What it means

- **At one instance, the bridge is free.** A frame of the maze makes a
  handful of calls (`gx:n_ext!`, `gx:c_ontrols!`, `gx:e_ye!`,
  `gx:r_ender!`), each about 0.01 to 0.02 ms of bridge: well under 1% of
  a 16.7 ms frame at 60 Hz. The demos keep the display's rate.
- **Calls cost, so a frame makes few.** About 100,000 calls a second
  means 1,000 calls a frame would take 10 ms of a 16.7 ms frame:
  per-object calls do not scale. A scene of many objects needs arrays
  in few calls (instancing), as the maze's level is one grid call and
  one sprites call.
- **At 10,000 instances, the text costs a quarter of a frame.** 30,000
  Floats take about 4.1 ms to cross; Saga 3's 10,000 instances of 4
  Floats (40,000 Floats) would take about 5.5 ms, plus about 1.7 ms to
  compute them in X_eTaL, every frame they all move: about 7 ms of 16.7.
  It fits at 60 Hz for one such array a frame, with little room for
  game logic. The typed path (ask E1; about eighty times faster in
  X_eTaL-extensions' measurement) would bring the crossing near the
  Rust figure. Until then, arrays sent once and changed in part (only
  what moved) are the plan for many instances.
- **Placing sprites had a fixed cost of about 0.7 ms, in graphics
  itself; fixed 2026-12-04.** `gx:p_lace!` (graphics-ops `sprites_set`)
  rebuilt the sprites' pipeline, shader and art, so moving one sprite
  cost as much as making the set. It now writes the instance buffer in
  place (`Sprites::set`), growing it to at least twice only when more
  sprites arrive than it holds: one sprite now costs a call, and
  10,000 cost the text's crossing (about 4.05 ms, unchanged) plus about
  0.5 ms to convert and upload.
