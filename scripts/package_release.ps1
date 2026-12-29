# Vane release packaging script (Windows x64)
# Usage: powershell -ExecutionPolicy Bypass -File scripts/package_release.ps1

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$DistRoot = Join-Path $RepoRoot "dist"
$DistDir = Join-Path $DistRoot "Vane"
$BinSrc = Join-Path $RepoRoot "target\release\vane-app.exe"
$WorkerSrc = Join-Path $RepoRoot "target\release\vEngineWorker.exe"
$SetupStubSrc = Join-Path $RepoRoot "target\release\VaneSetup.exe"
$ExeDst = Join-Path $DistDir "Vane.exe"
$WorkerDst = Join-Path $DistDir "vEngineWorker.exe"
$CefDst = Join-Path $DistDir "runtime\cef"

if (-not (Test-Path $BinSrc)) {
    throw "Release binary not found at $BinSrc. Run cargo build --release -p vane-app -p vane-worker -p vane-setup first."
}

New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DistDir "extensions") | Out-Null
New-Item -ItemType Directory -Force -Path $CefDst | Out-Null

# Preserve user data (vane_state.json, profile, extensions) while refreshing binaries
Copy-Item -Path $BinSrc -Destination $ExeDst -Force
if (Test-Path $WorkerSrc) {
    Copy-Item -Path $WorkerSrc -Destination $WorkerDst -Force
}

# Sync bundled icon
$IcoSrc = Join-Path $RepoRoot "crates\vane-app\assets\vane.ico"
$IcoDst = Join-Path $DistDir "vane.ico"
if (Test-Path $IcoSrc) {
    Copy-Item -Path $IcoSrc -Destination $IcoDst -Force
}

# Sync CEF 158 runtime files (excluding dev libs/headers/bootstrap)
$LocalSdk = Join-Path $RepoRoot "runtime\cef_sdk"
$CefSrc = if ($env:CEF_PATH -and (Test-Path (Join-Path $env:CEF_PATH "libcef.dll"))) {
    $env:CEF_PATH
} elseif (Test-Path (Join-Path $LocalSdk "libcef.dll")) {
    $LocalSdk
} else {
    Join-Path $env:USERPROFILE ".local\share\cef"
}

if (Test-Path (Join-Path $CefSrc "libcef.dll")) {
    $RuntimeFiles = @(
        "libcef.dll",
        "chrome_elf.dll",
        "d3dcompiler_47.dll",
        "dxcompiler.dll",
        "dxil.dll",
        "libEGL.dll",
        "libGLESv2.dll",
        "vk_swiftshader.dll",
        "vk_swiftshader_icd.json",
        "vulkan-1.dll",
        "icudtl.dat",
        "v8_context_snapshot.bin",
        "resources.pak",
        "chrome_100_percent.pak",
        "chrome_200_percent.pak"
    )
    foreach ($f in $RuntimeFiles) {
        $src = Join-Path $CefSrc $f
        if (Test-Path $src) {
            Copy-Item -Path $src -Destination (Join-Path $CefDst $f) -Force
        }
    }
    $LocalesDst = Join-Path $CefDst "locales"
    New-Item -ItemType Directory -Force -Path $LocalesDst | Out-Null
    $EnUsSrc = Join-Path $CefSrc "locales\en-US.pak"
    if (Test-Path $EnUsSrc) {
        Copy-Item -Path $EnUsSrc -Destination (Join-Path $LocalesDst "en-US.pak") -Force
    }
    Write-Host "  CEF Runtime: synced from $CefSrc -> $CefDst"
} else {
    Write-Warning "CEF runtime not found at $CefSrc (skipping runtime/cef copy)."
}

$VerInfo = (Get-Item $ExeDst).VersionInfo
$ProdVer = $VerInfo.ProductVersion
Write-Host "Packaged: $ExeDst"
Write-Host "  Product:     $($VerInfo.ProductName)"
Write-Host "  FileVersion: $($VerInfo.FileVersion)"
Write-Host "  ProdVersion: $ProdVer"
Write-Host "  Size:        $([math]::Round((Get-Item $ExeDst).Length / 1MB, 2)) MB"
if (Test-Path $WorkerDst) {
    $WVer = (Get-Item $WorkerDst).VersionInfo
    Write-Host "Packaged: $WorkerDst (v$($WVer.FileVersion), $([math]::Round((Get-Item $WorkerDst).Length / 1MB, 2)) MB)"
}

# Build standalone self-extracting VaneSetup-<ver>.exe
if (Test-Path $SetupStubSrc) {
    $StageDir = Join-Path $DistRoot "_sfx_stage"
    $PayloadZip = Join-Path $DistRoot "_sfx_payload.zip"
    $SetupOut = Join-Path $DistRoot "VaneSetup-$ProdVer.exe"
    if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
    if (Test-Path $PayloadZip) { Remove-Item -Force $PayloadZip }
    if (Test-Path $SetupOut) { Remove-Item -Force $SetupOut }
    New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

    Copy-Item -Path $ExeDst -Destination (Join-Path $StageDir "Vane.exe") -Force
    if (Test-Path $WorkerDst) {
        Copy-Item -Path $WorkerDst -Destination (Join-Path $StageDir "vEngineWorker.exe") -Force
    }
    if (Test-Path $IcoDst) {
        Copy-Item -Path $IcoDst -Destination (Join-Path $StageDir "vane.ico") -Force
    }

    Compress-Archive -Path (Join-Path $StageDir "*") -DestinationPath $PayloadZip -CompressionLevel Optimal -Force

    $outStream = [System.IO.File]::Create($SetupOut)
    try {
        $stubBytes = [System.IO.File]::ReadAllBytes($SetupStubSrc)
        $outStream.Write($stubBytes, 0, $stubBytes.Length)
        $zipStream = [System.IO.File]::OpenRead($PayloadZip)
        try {
            $zipStream.CopyTo($outStream)
        } finally {
            $zipStream.Dispose()
        }
    } finally {
        $outStream.Dispose()
    }

    Remove-Item -Recurse -Force $StageDir
    Remove-Item -Force $PayloadZip

    # Verify SHA-256 checksum manifest
    $Hash = (Get-FileHash -Path $SetupOut -Algorithm SHA256).Hash.ToLowerInvariant()
    $SumLine = "$Hash  VaneSetup-$ProdVer.exe"
    $SumPath = Join-Path $DistRoot "SHA256SUMS.txt"
    [System.IO.File]::WriteAllText($SumPath, "$SumLine`n", [System.Text.UTF8Encoding]::new($false))

    $SetupVer = (Get-Item $SetupOut).VersionInfo
    Write-Host "Packaged: $SetupOut"
    Write-Host "  FileVersion: $($SetupVer.FileVersion)"
    Write-Host "  Size:        $([math]::Round((Get-Item $SetupOut).Length / 1MB, 2)) MB"
    Write-Host "  SHA256:      $Hash"
    Write-Host "Wrote:    $SumPath"
} else {
    Write-Warning "VaneSetup stub not found at $SetupStubSrc (skipping SFX build)."
}
