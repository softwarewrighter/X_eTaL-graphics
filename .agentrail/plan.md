# foundations

Saga 1 of X_eTaL-graphics (docs/plan.md). Goal: a triangle and a
rotating cube rendered by the same Rust/wgpu code on macOS (Metal, and
Vulkan on KosmicKrisp), Linux (Vulkan), Windows (DX12 and Vulkan) and
Android (Vulkan), with adapter discovery, headless offscreen golden
tests and frame timing. No X_eTaL integration yet (Saga 2).

Governing decisions: docs/plan.md P1-P11. Source discussion (archival):
docs/research.txt.

Hosts: steps 1-6 run on super.local (M1 Ultra Mac Studio, macOS 26);
steps 7-9 on the Arch Linux machine (with a Windows machine for step 8
and an Android device for step 9). Each step names its host; on the
wrong host, stop and say so. Record verified results in
docs/platforms.md. iPhone/iPad are out of scope.

Every step: TDD, the minimal checks in CLAUDE.md, a CHANGES.md line,
commit, agentrail complete.
