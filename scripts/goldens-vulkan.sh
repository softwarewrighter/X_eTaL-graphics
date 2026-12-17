#!/bin/sh
# The offscreen golden tests on Vulkan through one driver.
# Usage: scripts/goldens-vulkan.sh ICD_JSON
set -eu
icd=${1:?usage: scripts/goldens-vulkan.sh ICD_JSON}
if [ ! -f "$icd" ]; then
    echo "no Vulkan driver manifest at $icd" >&2
    exit 2
fi

# On macOS the test binary cannot restart itself to update dyld's path.
if [ "$(uname -s)" = Darwin ]; then
    lib=${VULKAN_SDK:+$VULKAN_SDK/lib:}/opt/homebrew/lib:/usr/local/lib
    export DYLD_FALLBACK_LIBRARY_PATH="$lib:/usr/lib"
fi

export VK_DRIVER_FILES="$icd" XETAL_GFX_BACKEND=vulkan
cargo test -p graphics-wgpu --test offscreen --test walk --test maze --test instancing --test rooms --test skinning -- --nocapture
# the same goldens drawn through the operations X_eTaL drives
cargo test -p graphics-ops --test goldens --test sculta_asks --test transforms --test trees --test gltf --test materials --test post --test rooms --test skinning -- --nocapture
# the X_eTaL-built goldens that open the backend XETAL_GFX_BACKEND names
cd host && exec cargo test --test demos -- --nocapture the_robot_arm sculta_glbs materials_set frames_finished the_rooms_demo skinned_glbs the_animation_demo
