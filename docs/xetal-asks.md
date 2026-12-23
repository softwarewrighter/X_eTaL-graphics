# Asks of X_eTaL and X_eTaL-extensions

What this repository needs from X_eTaL and X_eTaL-extensions, which it
uses only at the pinned commits (XETAL_COMMIT, EXTENSIONS_COMMIT) and
never edits (CLAUDE.md rule 9). Each question from the Saga 1
retrospective (docs/plan.md) is answered from the pinned sources where
they settle it; what they do not settle is an ask for the owners.
Asks are drafts: filing one upstream is the user's decision.

Pins (2026-12-01): X_eTaL-extensions ecf574e4, which pins X_eTaL
bcdd3530 (the same commit is XETAL_COMMIT here). `just pins` clones
both into work/ and builds the extension SDK and loader; `just pins
--check` (in the gate) checks that the two pins pair.

Since 2026-12-11 (the user's go): XETAL_COMMIT is c8b09e7a, ahead of
the extensions' bcdd3530, for `d_ata<`, `.xtln` and `[]ARGS`
(try-3D-modelling-engines' ask T7). `just pins --check` holds that the extensions'
X_eTaL is ours or an ancestor of it; their SDK and loader build on
ours, their host xetal-x does not (its main.rs predates X_eTaL's
`Run { args }` and `Drawing::new(.., script)`), so xetal-xg stands in
for it. `just repin-xetal` moves the pin again.

Paths below are in X_eTaL-extensions at ecf574e4 unless marked
X_eTaL.

## The six questions

### 1. Windows from a package built here

Answered: xetal-x links window-owning extensions into itself from a
fixed list (`HOST_LINKED` in crates/xetal-x/src/ext.rs:45-48: canvas
and scene, path dependencies with the `static` feature,
crates/xetal-x/Cargo.toml:34-37). A manifest with `host = true` names
one of them (crates/xetal-ext-loader/src/manifest.rs:32-36); any other
fails with "must be linked into the host, and xetal-x does not link
it" (ext.rs:59-73). There is no hook for another repository's
extension.

Not settled: whether another repository may build its own host the
way xetal-x does (crates/xetal-x/src/main.rs:24-107: load packages,
`ExtStore::new`, `xetal_store::install`, the program on a thread,
`xetal_ext_ui::serve` on the main thread). The pieces are crates in
the workspace (xetal-ext-bridge, xetal-ext-loader, xetal-ext-ui), not
published, built against X_eTaL by path in work/xetal
(crates/xetal-ext-bridge/Cargo.toml:11-12); the closest text is
xetal-ext-ui's error "windows need xetal-x (or another host serving
the main thread)" (crates/xetal-ext-ui/src/lib.rs:96).

Route chosen (2026-12-02, the user's decision, docs/plan.md P12): a
host binary built here from those crates, `graphics` linked in.

- **Ask G1** (X_eTaL-extensions): is a host built outside this
  workspace from xetal-ext-bridge, xetal-ext-loader and xetal-ext-ui
  a supported use? If so, which of their items are its API (today:
  `ExtStore`, `Registry`, `Ui::open`, `on_main`, `serve`, `Events`),
  and will changes to them be noted as E14 asks for evaluator types?
- **Ask G2** (X_eTaL-extensions, later): a registration hook so xetal-x
  can link a third-party window-owning extension without editing
  `HOST_LINKED` (a feature-gated list, or a registry of descriptors
  passed at startup).

### 2. The event loop and drawing at the display's rate

Answered: code runs on the main thread through `on_main(job)`, which
blocks until the job has run (crates/xetal-ext-ui/src/lib.rs:91-114);
`Ui::open(attributes, make)` creates a window and hands `make` an
`Arc<Window>` (lib.rs:48-62), where a wgpu surface can be built. A
`Surface` sees window events only (lib.rs:26-33). The loop pumps
events every 4 ms until done (lib.rs:215-221) and sets no
`ControlFlow`. Pacing belongs to the program: `Events::next(wait)`
returns "frame" when nothing arrives in time (lib.rs:268-287); scene
and canvas wait 16.667 ms and ask for a redraw through `on_main`
(extensions/scene/rust/src/lib.rs:285-292, 536). winit 0.30.13, the
same as here.

Not settled: drawing paced by the display (vsync). A frame drawn in
`RedrawRequested` with a FIFO present mode waits for the display on
the main thread, which also serves every other window's events.

- **Ask G3** (X_eTaL-extensions): may a `Surface` draw continuously
  (a redraw requested after every frame, presentation waiting for
  vsync on the main thread), or should drawing stay at the program's
  tick? A per-frame callback on `Surface` would let a GPU surface
  draw at the display's rate without the program's tick.

What xetal-xg does (Saga 2 step 6): the window and its wgpu surface
are made on the main thread (`on_main`), then the surface is drawn
and presented from the program's thread, so a vsync wait blocks the
program, not the main thread; `gx:n_ext!` returns `frame` on a steady
cadence at the monitor's refresh rate. On macOS (Metal) this keeps
about 62 fps at the display's 60 Hz. G3 stays open: whether presenting off the main
thread is a pattern xetal-ext-ui means to support (on every platform)
is the owners' answer.

### 3. Resource ids

Answered: ABI V1 has no handles: tags 0, 5, 7 and 8 are reserved and
rejected (docs/abi-v1.md:48-49; crates/xetal-ext-abi/src/model.rs:63-64).
Extensions keep state under Int ids by convention (plan M3,
docs/plan.md:291; audio's `HashMap<i64, Open>`,
extensions/audio/rust/src/lib.rs:29-30; scene's `AtomicI64` counter,
extensions/scene/rust/src/lib.rs:258-259, 317). Handles come "only
when a demo needs them" (docs/plan.md:113, A15).

So graphics ids are Ints, with the kind and a generation packed in
them and checked on every use (Saga 2 step 2). No ask.

### 4. Bandwidth

Answered: the `ext:` text channel moves about 220,000 calls and 2.6
million Floats a second natively, 16,000 calls and 1.7 million Floats
in Chrome (docs/bridge.md:83-93). The typed path (xetal-ext-values)
is about eighty times faster for a 65536 x 3 Float round trip
(bridge.md:96-113), but "X_eTaL code cannot make the typed call until
E1" (a native hook; docs/xetal-asks.md:15, 82-122). In X_eTaL, E1 is
"planned, Saga 23" (X_eTaL docs/asks.md:283; plan.md:1906-1917) with
no date (plan.md:778-785).

For this repository: the maze is a few calls a level and one camera
call a frame, well within the text channel. Saga 3's 10,000 instances
of 4 Floats (40,000 Floats a frame, about 15 ms at 2.6 million a
second) are not, until E1 or a host that runs the evaluator itself.

Measured here (docs/bridge-cost.md, `just bridge-cost`, Metal on
super.local): about 104,000 calls a second, and 30,000 Floats out in
about 4.1 ms more than the same call from Rust (about 7.3 million
Floats a second one way). 40,000 Floats a frame would take about
5.5 ms, plus about 1.7 ms to compute them in X_eTaL: it fits at 60 Hz,
but with little room for anything else.

- **Ask G4** (X_eTaL, through the extensions' E1): a date or an order
  for E1 relative to Saga 3 here; until then Saga 3 measures the text
  channel and plans instancing from arrays sent once and updated in
  part.

### 5. Pinning

Answered: X_eTaL-extensions pins X_eTaL in XETAL_COMMIT (bcdd3530),
checked by scripts/check-vendor.sh:12-15 and the gate
(scripts/gate.sh:52), and moves the pin "at a saga start or when an
ask lands; never mid-step" (docs/plan.md:947-948). This repository
pins EXTENSIONS_COMMIT and takes XETAL_COMMIT from it, so the two
always pair (`just pins --check`). E14 asks for "a notice when the
evaluator's public Rust types change" for every crate built on
X_eTaL's crates (docs/xetal-asks.md:28); a graphics host built on
xetal-ext-values or xetal-store is one. X_eTaL has not taken E14 in
yet (X_eTaL asks.toml lists E1-E8).

Found since (2026-12-11): the pins no longer pair; see "Pins" above.
Paired again 2026-12-12: X_eTaL-extensions a94d3824 (its step 047,
code 7263c7d7) pins c8b09e7a too, with `Value::View` crossing as its
items and xetal-x on X_eTaL's new CLI; EXTENSIONS_COMMIT is a94d3824
and xetal-x builds and pins the facade's types again. Its E14 is open
again (Value::View came without notice); nothing here matches on
xetal_value::Value.

- **Ask G5** (X_eTaL-extensions): count a downstream host (this
  repository) among E14's crates, and say in CHANGES.md when a pin
  move changes the bridge, loader or UI crates' API.

### 6. scene, canvas and the GPU

Answered: scene and canvas draw on the CPU with softbuffer, so a frame
is identical with and without a window and the gate pins pictures;
"wgpu waits until a scene outgrows the CPU" (docs/plan.md:305-310,
M7; extensions/scene/docs/README.md:10-17). No wgpu step, graphics
package or GPU path is planned there.

- **Ask G6** (X_eTaL-extensions): when a scene outgrows the CPU,
  should it draw through `graphics` (this repository's package), or
  should scene gain its own wgpu path? Until answered, `graphics` is
  a separate package with its own facade and does not replace scene.

## Found while building

### The loader's library search and newer cargo

Saga 2 step 4: an extension's own integration tests cannot find its
shared library among the test binary's ancestors with cargo 1.100,
which builds the library in target/debug/build/PACKAGE/HASH/out under
another HASH than the test binary (xetal-ext-loader's own test, which
loads hello as a dependency, is not affected: dependencies are copied
to target/debug). extension/rust/tests/loader.rs searches those
directories itself.

- **Ask G7** (X_eTaL-extensions, small): a helper in xetal-ext-loader
  (or the template's test) that finds a package's freshly built
  library under cargo's per-unit build directories.

### A cargo 1.100 warning in the pinned workspace

Saga 2 step 5: building xetal-x (and checking the SDK) at
EXTENSIONS_COMMIT with cargo 1.100 warns "missing `[lints]` to
inherit `[workspace.lints]`" for crates/xetal-x/Cargo.toml (cargo's new
`missing_lints_inheritance` lint). The pinned copy is never edited
here, so the warning shows in `just pins`, `just xetal-x` and the gate
until the pin moves past a fix.

- **Ask G8** (X_eTaL-extensions, small): add `[lints] workspace = true`
  to crates/xetal-x/Cargo.toml (and any other member the lint names).
