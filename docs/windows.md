# Windows build and verification

## Build on Arch Linux

Install the Arch packages `mingw-w64-gcc` and `zip`. Install Rust's
Windows GNU target, then build and test the archive from the repository
root.

```sh
rustup target add x86_64-pc-windows-gnu
just build-windows
unzip -t work/xetal-gfx-x86_64-pc-windows-gnu.zip
```

The ZIP contains the release `xetal-gfx.exe` at its root. Extract
it on a 64-bit Windows PC with a current GPU driver that supports
Direct3D 12 and Vulkan.

## Check adapter discovery and windowed rendering

Open PowerShell in the extracted directory. Save the adapter reports,
then run each scene on both backends with vsync enabled and disabled.
Keep the desktop unlocked so the windows can present frames.

```powershell
New-Item -ItemType Directory -Force results | Out-Null
foreach ($backend in 'dx12', 'vulkan') {
    .\xetal-gfx.exe --backend $backend info --json |
        Set-Content "results/info-$backend.json"
    if ($LASTEXITCODE -ne 0) { throw "Adapter probe failed for $backend" }
    foreach ($scene in 'triangle', 'cube') {
        foreach ($vsync in 'on', 'off') {
            $run = "results/$backend-$scene-$vsync"
            .\xetal-gfx.exe --backend $backend demo $scene --vsync $vsync `
                --seconds 10 --json-metrics "$run.json" --capture "$run.png"
            if ($LASTEXITCODE -ne 0) { throw "Demo failed for $run" }
        }
    }
}
```

Open the captures and check that the triangle and cube are visible.
Record the Windows version and build, GPU and driver, backend, window
size, and the FPS, mean, p50, p99, and 1% low from each run.

## Check the offscreen goldens

On the same Windows machine, install Rust and the native build tools
for its Windows toolchain. From a checkout of the same source revision
run the tolerance-based offscreen suite for each backend.

```powershell
try {
    foreach ($backend in 'dx12', 'vulkan') {
        $env:XETAL_GFX_BACKEND = $backend
        cargo test --locked -p graphics-wgpu --test offscreen -- --nocapture
        if ($LASTEXITCODE -ne 0) { throw "Offscreen suite failed for $backend" }
    }
} finally {
    Remove-Item Env:XETAL_GFX_BACKEND -ErrorAction SilentlyContinue
}
```

Check that both image comparison tests execute for each backend.
A `SKIP: no ... adapter` line means that backend remains unverified.
On a comparison failure, save the actual and diff PNGs from
`work/golden/` before running the next backend.
