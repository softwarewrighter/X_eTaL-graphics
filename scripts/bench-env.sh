# Sourced by scripts/bench.sh and scripts/bench-xtl.sh: from $driver
# (auto, metal, vulkan, gl, dx12; kk or mvk on macOS; lavapipe on
# Linux) set $backend and VK_DRIVER_FILES, $shared (is the screen
# being shared?) and $out (the results file).

backend=$driver
icd=
case $driver in
    kk) backend=vulkan icd=/opt/homebrew/share/vulkan/icd.d/kosmickrisp_mesa_icd.aarch64.json ;;
    mvk) backend=vulkan icd=/opt/homebrew/etc/vulkan/icd.d/MoltenVK_icd.json ;;
    lavapipe)
        backend=vulkan
        for f in /usr/share/vulkan/icd.d/lvp_icd*.json; do icd=$f; break; done
        ;;
esac
if [ -n "$icd" ]; then
    if [ ! -f "$icd" ]; then
        echo "no Vulkan driver manifest for $driver at $icd" >&2
        exit 2
    fi
    export VK_DRIVER_FILES="$icd"
fi
# Vulkan on macOS: the loader from Homebrew (or the SDK).
if [ "$(uname -s)" = Darwin ] && [ "$backend" = vulkan ]; then
    lib=${VULKAN_SDK:+$VULKAN_SDK/lib:}/opt/homebrew/lib:/usr/local/lib
    export DYLD_FALLBACK_LIBRARY_PATH="$lib:/usr/lib"
fi

# A shared screen slows what a window shows: record it. macOS runs
# screensharingd only while someone is viewing; elsewhere unknown.
shared=unknown
if [ "$(uname -s)" = Darwin ]; then
    if pgrep -x screensharingd >/dev/null; then shared=yes; else shared=no; fi
fi

out=bench/results/$(date -u +%Y%m%dT%H%M%SZ)-$(uname -n | cut -d. -f1)-$driver-$mode.json
