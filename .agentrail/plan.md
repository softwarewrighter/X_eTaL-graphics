# platforms (deferred)

Deferred from Saga 1 (foundations), whose steps 7-9 needed the Arch
Linux machine (and a Windows machine and an Android device) while
Saga 1 ran on super.local. Goal: the triangle and cube demos, the
offscreen goldens and `xetal-gfx info` verified on Linux (Vulkan, GL),
Windows (DX12, Vulkan) and Android (Vulkan), with results in
docs/platforms.md, as Saga 1 did for macOS (Metal, Vulkan on
KosmicKrisp and MoltenVK).

Governing decisions: docs/plan.md P1-P11. Source discussion
(archival): docs/research.txt.

Hosts: every step starts on the Arch Linux machine; each step names
any other machine it needs. On the wrong host, stop and say so.
Record verified results in docs/platforms.md. iPhone/iPad are out of
scope.

Every step: TDD, the minimal checks in CLAUDE.md, a CHANGES.md line,
commit, agentrail complete.
