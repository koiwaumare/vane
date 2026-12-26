# Vane release packaging script (Windows x64)
# Usage: powershell -ExecutionPolicy Bypass -File scripts/package_release.ps1

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$DistDir = Join-Path $RepoRoot "dist\Vane"
$BinSrc = Join-Path $RepoRoot "target\release\vane-app.exe"
$WorkerSrc = Join-Path $RepoRoot "target\release\vEngineWorker.exe"
$ExeDst = Join-Path $DistDir "Vane.exe"
$WorkerDst = Join-Path $DistDir "vEngineWorker.exe"
$CefDst = Join-Path $DistDir "runtime\cef"

if (-not (Test-Path $BinSrc)) {
    throw "Release binary not found at $BinSrc. Run cargo build --release -p vane-app -p vane-worker first."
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
if (Test-Path $IcoSrc) {
    Copy-Item -Path $IcoSrc -Destination (Join-Path $DistDir "vane.ico") -Force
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
Write-Host "Packaged: $ExeDst"
Write-Host "  Product:     $($VerInfo.ProductName)"
Write-Host "  FileVersion: $($VerInfo.FileVersion)"
Write-Host "  ProdVersion: $($VerInfo.ProductVersion)"
Write-Host "  Size:        $([math]::Round((Get-Item $ExeDst).Length / 1MB, 2)) MB"
if (Test-Path $WorkerDst) {
    $WVer = (Get-Item $WorkerDst).VersionInfo
    Write-Host "Packaged: $WorkerDst (v$($WVer.FileVersion), $([math]::Round((Get-Item $WorkerDst).Length / 1MB, 2)) MB)"
}
