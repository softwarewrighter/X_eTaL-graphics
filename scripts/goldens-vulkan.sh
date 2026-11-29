#!/bin/sh
# The offscreen golden tests on Vulkan through one driver (macOS).
# Usage: scripts/goldens-vulkan.sh ICD_JSON
# xetal-gfx finds the Vulkan loader by itself; a test binary cannot
# restart itself, so the loader's directory is put on dyld's path here.
set -eu
icd=${1:?usage: scripts/goldens-vulkan.sh ICD_JSON}
[ -f "$icd" ] || { echo "no Vulkan driver manifest at $icd (brew install mesa molten-vk)" >&2; exit 2; }
lib=${VULKAN_SDK:+$VULKAN_SDK/lib:}/opt/homebrew/lib:/usr/local/lib
DYLD_FALLBACK_LIBRARY_PATH="$lib:/usr/lib" VK_DRIVER_FILES="$icd" XETAL_GFX_BACKEND=vulkan \
    cargo test -p graphics-wgpu --test offscreen
