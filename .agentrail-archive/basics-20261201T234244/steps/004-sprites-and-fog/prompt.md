Host: super.local. Sprites and fog (Saga 2b step 4).
- Billboard sprites: instanced quads that face the camera, alpha tested (no sorting needed), original procedural sprite art (e.g. a lamp, a barrel, a plant) in the texture array or a sprite atlas; positions given as an array (as X_eTaL will send them). Unit tests for the billboard math first.
- Distance fog (linear or exponential, a color) and light falling off with distance; per-cell brightness in the grid level (dark corridors, lit rooms).
- Goldens from fixed cameras with sprites and fog; Metal, KosmicKrisp, MoltenVK; window if the screen is unlocked; docs, README, CHANGES.
