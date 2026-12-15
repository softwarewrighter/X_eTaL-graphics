# X_eTaL-graphics tasks. Recipes call scripts/*.sh, which hold the
# logic, so the gate has one implementation. `just` alone lists them.

set positional-arguments

gfx := "./target/debug/xetal-gfx"

# List the recipes
default:
    @just --list

# Build the workspace (debug)
build:
    cargo build --workspace

# Build optimized (frame timings and benchmarks use this)
build-release:
    cargo build --workspace --release

# Cross-build and package the x86-64 Windows CLI (Arch Linux)
build-windows:
    scripts/build-windows.sh

# X_eTaL and X_eTaL-extensions at their pinned commits, in work/ (just pins --check: the pins only)
pins *args="":
    scripts/pins.sh {{args}}

# Move XETAL_COMMIT to a newer X_eTaL: ../X_eTaL's origin/main, or the ref given (just repin-xetal REF)
repin-xetal *args="":
    scripts/repin-xetal.sh {{args}}

# The graphics extension package: pins, fmt, clippy, its loader tests (just extension build: the library only)
extension *args="":
    scripts/extension.sh {{args}}

# Build xetal-x (X_eTaL-extensions' host) from the pins; prints its path (only while XETAL_COMMIT is the extensions' own)
xetal-x:
    scripts/xetal-x.sh

# xetal-xg, the host with graphics linked in (host/): fmt, clippy, tests (just host build: the release binary)
host *args="":
    scripts/host.sh {{args}}

# What a frame's calls cost over the bridge, from X_eTaL and from Rust (release; docs/bridge-cost.md)
bridge-cost:
    scripts/bridge-cost.sh

# Run an X_eTaL program with xetal-xg, whose graphics windows open on this screen (just xg FILE)
xg *args:
    scripts/host.sh run {{args}}

# Run every test
test:
    cargo test --workspace

# The gate: fmt, clippy, tests, goldens, other targets, docs
gate:
    scripts/gate.sh

# cargo check the workspace for the other platforms' targets
check-targets *targets:
    scripts/check-targets.sh "$@"

# Run the reg-rs CLI goldens (or any reg-rs command: just reg list)
reg *args="run":
    scripts/reg.sh "$@"

# The backends this platform offers (BACKEND selects, e.g. vulkan)
backends backend="auto": build
    {{gfx}} --backend {{backend}} backends

# Adapter information: driver, features, limits, profile
info backend="auto": build
    {{gfx}} --backend {{backend}} info

# Render a scene offscreen to a PNG, e.g. just render triangle work/tri.png 640x480
render scene out size="512x512" backend="auto": build
    {{gfx}} --backend {{backend}} render {{scene}} --out {{out}} --size {{size}}

# Write levels/rooms.glb from levels/rooms.map (the rooms scene's meshes)
rooms-glb:
    scripts/rooms-glb.sh

# Rewrite the golden images from this host's renders (review the diff before committing)
bless:
    XETAL_GFX_BLESS=1 cargo test -p graphics-wgpu --test offscreen

# Show a scene in a window with frame timing, e.g. just demo triangle metal off
demo name backend="auto" vsync="on": build-release
    ./target/release/xetal-gfx --backend {{backend}} demo {{name}} --vsync {{vsync}}

# Vulkan on macOS through one driver, chosen with the loader's VK_DRIVER_FILES
kk_icd := "/opt/homebrew/share/vulkan/icd.d/kosmickrisp_mesa_icd.aarch64.json"
mvk_icd := "/opt/homebrew/etc/vulkan/icd.d/MoltenVK_icd.json"

# A scene in a window on Vulkan over Metal via KosmicKrisp, e.g. just demo-kk cube off
demo-kk name vsync="on": build-release
    VK_DRIVER_FILES={{kk_icd}} ./target/release/xetal-gfx --backend vulkan demo {{name}} --vsync {{vsync}}

# A scene in a window on Vulkan over Metal via MoltenVK, e.g. just demo-mvk cube off
demo-mvk name vsync="on": build-release
    VK_DRIVER_FILES={{mvk_icd}} ./target/release/xetal-gfx --backend vulkan demo {{name}} --vsync {{vsync}}

# The offscreen goldens on Vulkan via KosmicKrisp (macOS; Homebrew's loader)
goldens-kk:
    scripts/goldens-vulkan.sh {{kk_icd}}

# The offscreen goldens on Vulkan via MoltenVK (macOS; Homebrew's loader)
goldens-mvk:
    scripts/goldens-vulkan.sh {{mvk_icd}}

# The offscreen goldens on Linux using Mesa's Vulkan software driver
goldens-lavapipe icd="/usr/share/vulkan/icd.d/lvp_icd.json":
    scripts/goldens-vulkan.sh {{quote(icd)}}

# The benchmark lab: fixed scenes and counts, JSON under bench/results/ (docs/bench.md),
# e.g. just bench metal, just bench kk window, just bench vulkan offscreen --only instancing
bench driver="auto" mode="offscreen" *args:
    scripts/bench.sh {{driver}} {{mode}} {{args}}

# The same field cases from X_eTaL through xetal-xg, offscreen (docs/bench.md), e.g. just bench-xtl metal
bench-xtl driver="auto":
    scripts/bench-xtl.sh {{driver}}

# Metal vs Vulkan over Metal timings (macOS, at the machine, no Screen Sharing), e.g. just compare-macos 10
compare-macos seconds="10":
    scripts/compare-macos.sh {{seconds}}

# sw-checklist over this repository's own crates (work/'s pinned clones left out; docs/toolchain.md)
checklist:
    scripts/checklist.sh

# Start a saga kept under sagas/NAME/ as the active agentrail saga, e.g. just start-saga platforms
start-saga name:
    scripts/start-saga.sh {{name}}

# Build the live demo (WebGPU) into pages/; commit it, and a push publishes it
pages:
    scripts/build-pages.sh

# Check pages/ in headless Chrome (WebGPU): every scene draws, the keys and mouse answer; screenshots in target/check-pages/
check-pages:
    scripts/check-pages.sh

# Preview pages/ as GitHub Pages serves it, at http://127.0.0.1:8470/X_eTaL-graphics/ (WebGPU needs localhost or https)
serve-pages:
    @rm -rf target/serve && mkdir -p target/serve && ln -s "$PWD/pages" target/serve/X_eTaL-graphics
    python3 -m http.server 8470 --bind 127.0.0.1 --directory target/serve

# The never-deferred checks: no build warning and clippy -D warnings, every Cargo workspace or those under the directories named (docs/toolchain.md)
warnings *dirs:
    scripts/check-warnings.sh {{dirs}}

# After rustup update: move rust-toolchain.toml to the new stable (or VERSION) and run the warning check
toolchain-bump *version:
    scripts/toolchain-bump.sh {{version}}
