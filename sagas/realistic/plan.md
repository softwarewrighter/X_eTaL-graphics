# realistic (Saga 5): tiers 3 and 4, from try-3D-modelling-engines' models

Goal: tiers 3 and 4 of the rendering roadmap (docs/plan.md, "The
rendering roadmap" and "Saga 5 steps", approved by the user
2026-12-09), starting from what try-3D-modelling-engines asks (try-3D-modelling-engines
docs/xetal-graphics-asks.md: T2 node trees, T3 glTF with its nodes, T6
materials, T4 skinning): Sculta's models, rigs and castles are the
first assets drawn. Then the Quake tier (rooms, skybox, clustered
point lights, particles) and the modern tier (shadows, HDR, bloom,
image-based lighting, SSAO, skinning), ending in the castle; optional
ray tracing; the Arch run.

Governing decisions: docs/plan.md P1-P12, the Saga 2 and Saga 3
retrospectives. X_eTaL and X_eTaL-extensions stay at their pins
(CLAUDE.md rule 9); ask T7 waits for X_eTaL-extensions to move its pin.
try-3D-modelling-engines' GLBs may be copied into tests/ as fixtures (the user,
2026-12-09). sw-checklist errors are fixed before features (the user,
2026-12-09). Window benchmarks with the screen unshared are deferred
until the user says. Host: super.local unless a step says otherwise.

Every step: TDD, the minimal checks in CLAUDE.md, a CHANGES.md line,
commit, agentrail complete. Every picture drawn from X_eTaL is held to
the golden the Rust side draws, on Metal, KosmicKrisp and MoltenVK.
Steps that need the user's decision stop and ask.
