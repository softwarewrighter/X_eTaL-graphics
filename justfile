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

# Rewrite the golden images from this host's renders (review the diff before committing)
bless:
    XETAL_GFX_BLESS=1 cargo test -p graphics-wgpu --test offscreen

# Show a scene in a window with frame timing, e.g. just demo triangle metal off
demo name backend="auto" vsync="on": build-release
    ./target/release/xetal-gfx --backend {{backend}} demo {{name}} --vsync {{vsync}}
