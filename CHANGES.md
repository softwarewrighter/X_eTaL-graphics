# Changes

Every commit, newest first, grouped by day in Pacific time, as committed.

Categories: `feat` new capability, `fix` a bug or wrong behavior,
`refactor` structure without behavior change, `test` tests only,
`build` build and tooling, `platform` bring-up or a fix for one
platform or backend, `shader` WGSL shaders, `docs` documentation,
`plan` saga planning and reordering, `release` milestone release,
`chore` agentrail bookkeeping (step complete, saga archive).

Each entry begins with its commit's time (HH:MM, Pacific), as in
X_eTaL; `scripts/check-changes.py` (in the gate) checks the form.

## Versions

Each version is an annotated tag (`git tag -l --format='%(contents)'
TAG` gives its notes).

| Version | Commit | Date | Built against X_eTaL | What |
| ------- | ------ | ---- | -------------------- | ---- |
| (untagged) | main | since 2026-11-28 | -- (no X_eTaL yet) | everything below |

## 2026-11-28

- 12:45 `feat` the workspace (Saga 1 step 1, scaffold): crates graphics-core (backends, platforms and what each offers, profiles G0-G3, errors; no GPU), graphics-wgpu (backend selection to wgpu's backend sets) and graphics-native (`xetal-gfx`: the --version block, --backend / XETAL_GFX_BACKEND with no silent fallback, `backends [--all]`); the justfile, scripts/gate.sh, scripts/check-targets.sh (cargo check for macOS, Linux, Windows and Android: all four pass on super.local), scripts/reg.sh with six goldens, scripts/check-changes.py; README in the X_eTaL style; this file; docs/platforms.md.
- 12:34 `plan` setup: CLAUDE.md (AGENTS.md a symlink) with the agentrail briefing and this repository's policy, COPYRIGHT and LICENSE (MIT), .gitignore, docs/research.pdf and docs/research.txt, docs/plan.md (decisions P1-P11, the saga roadmap), the foundations saga's ten steps.
- 11:51 `chore` the empty repository.
