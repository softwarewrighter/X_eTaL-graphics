# basics (Saga 2b): first-person basics, tiers 0 and 1

The rendering roadmap in docs/plan.md: X_eTaL games get better in-game
graphics, tier by tier, after first-person games. This saga is tiers 0
and 1, toward demo `04-maze`: a small original Wolfenstein-style level,
defined by an X_eTaL array, walked through in first person.

Started on super.local on 2026-12-01 with the two steps that need no
X_eTaL (the user's request): the first-person camera and textures. The
rest of Saga 2b (glTF, the grid level, sprites and fog, the X_eTaL
maze, other hosts, retro) is added when it is reached; the X_eTaL steps
wait for Saga 2 (the bridge).

Governing decisions: docs/plan.md P1-P11. Hosts: super.local (Metal,
and Vulkan on KosmicKrisp), unless a step says otherwise. Original
levels, textures and names only: the games are a measure of technique,
never material to copy.

Every step: TDD, the minimal checks in CLAUDE.md, a CHANGES.md line,
commit, agentrail complete.
