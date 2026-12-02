Host: super.local. The grid level (Saga 2b step 3).
- graphics-math: a level from a 2-D grid of cell codes given as an array (width, height, one byte a cell: open floor, or a wall of a material; floor and ceiling materials for open cells), the shape the bridge will later pass from X_eTaL. Built into one mesh with only the wall faces that face an open cell (no hidden faces), floor and ceiling quads, textures in world space. Unit tests first: face counts on small grids, bounds, bad input (wrong length, zero size) as errors, never panics.
- A map text format for the native demo (one character a cell, e.g. `#` brick, `S` stone, `.` open), parsed with errors that name the line and column; an original maze in `levels/` (no copied levels).
- A `maze` scene (or the walk scene reading a map), offscreen goldens from two fixed cameras, looked at before committing.
- Collision in the demo's game state (P9): the camera stays out of wall cells, sliding along walls; unit tested.
- Metal, KosmicKrisp, MoltenVK offscreen; window if the screen is unlocked; docs/platforms.md, README, CHANGES.
