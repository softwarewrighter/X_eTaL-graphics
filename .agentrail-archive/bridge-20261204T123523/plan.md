# bridge (Saga 2): X_eTaL draws

Goal: an X_eTaL program draws the triangle, the cube and the maze
through the extension infrastructure of ../X_eTaL-extensions (ABI V1
cdylib + a `Graphics.xtl` facade written with `Ffi.xtlm`), without
changing the base language. X_eTaL and X_eTaL-extensions are used only
at pinned commits (XETAL_COMMIT, EXTENSIONS_COMMIT); needs go in
docs/xetal-asks.md, never as fixes in those repositories (CLAUDE.md
rule 9).

Governing decisions: docs/plan.md P1-P11, especially P8 (the
operations) and the six questions of the Saga 1 retrospective. Host:
super.local unless a step says otherwise.

The bridge's cost is a call, not a byte: a level is three arrays (cell
codes, cell light, sprites), a frame one camera. Saga 2b's grid and
sprites are the shapes to carry.

Every step: TDD, the minimal checks in CLAUDE.md, a CHANGES.md line,
commit, agentrail complete. Steps that need the user's decision (which
host route for windows, anything filed upstream) stop and ask.
