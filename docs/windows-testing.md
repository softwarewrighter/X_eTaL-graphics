# Manual Windows GPU testing

Send the tester `xetal-gfx-x86_64-pc-windows-gnu.zip` through your
usual file-sharing service. The tester needs a 64-bit Windows laptop
and PowerShell. No AI agent, Rust installation, or source checkout is
needed.

## Run the test

Extract the ZIP and open PowerShell in the folder containing
`xetal-gfx.exe`. Keep the laptop awake and the desktop unlocked.
Paste the block below. It tests the triangle and spinning cube on
Direct3D 12 and Vulkan, with vsync on and off. Each demo takes about
10 seconds.

If a backend fails on your GPU, keep the error files. A failed
adapter probe skips that backend and continues with the other one.

```powershell
New-Item -ItemType Directory -Force results | Out-Null
.\xetal-gfx.exe --version | Out-File results\version.txt
Get-CimInstance Win32_OperatingSystem |
    Select-Object Caption, Version, BuildNumber |
    Out-File results\system.txt
Get-CimInstance Win32_VideoController |
    Select-Object Name, DriverVersion |
    Out-File results\system.txt -Append

foreach ($backend in 'dx12', 'vulkan') {
    .\xetal-gfx.exe --backend $backend info --json `
        > "results\info-$backend.json" 2> "results\info-$backend.err.txt"
    if ($LASTEXITCODE -ne 0) {
        Write-Host "$backend adapter probe failed. Continuing."
        continue
    }

    foreach ($scene in 'triangle', 'cube') {
        foreach ($vsync in 'on', 'off') {
            $run = "results\$backend-$scene-$vsync"
            .\xetal-gfx.exe --backend $backend demo $scene --vsync $vsync `
                --seconds 10 --json-metrics "$run.json" --capture "$run.png" `
                > "$run.log" 2> "$run.err.txt"
        }
    }
}

Compress-Archive -Path results -DestinationPath windows-gpu-results.zip -Force
```

## Send back the results

Return `windows-gpu-results.zip` to the person who sent you the build.
Include a short note if any window appeared blank, displayed visual
glitches, or froze. Mention the backend and scene if you know them.
The ZIP contains the GPU and driver details, adapter reports,
screenshots, frame timings, and error logs.
