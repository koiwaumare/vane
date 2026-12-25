# Vane release packaging script (Windows x64)
# Usage: powershell -ExecutionPolicy Bypass -File scripts/package_release.ps1

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$DistDir = Join-Path $RepoRoot "dist\Vane"
$BinSrc = Join-Path $RepoRoot "target\release\vane-app.exe"
$ExeDst = Join-Path $DistDir "Vane.exe"

if (-not (Test-Path $BinSrc)) {
    throw "Release binary not found at $BinSrc. Run cargo build --release -p vane-app first."
}

New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DistDir "extensions") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DistDir "runtime\cef") | Out-Null

# Preserve user data (vane_state.json, profile, extensions) while refreshing Vane.exe
Copy-Item -Path $BinSrc -Destination $ExeDst -Force

# Sync bundled icon and README
$IcoSrc = Join-Path $RepoRoot "crates\vane-app\assets\vane.ico"
if (Test-Path $IcoSrc) {
    Copy-Item -Path $IcoSrc -Destination (Join-Path $DistDir "vane.ico") -Force
}

$VerInfo = (Get-Item $ExeDst).VersionInfo
Write-Host "Packaged: $ExeDst"
Write-Host "  Product:     $($VerInfo.ProductName)"
Write-Host "  FileVersion: $($VerInfo.FileVersion)"
Write-Host "  ProdVersion: $($VerInfo.ProductVersion)"
Write-Host "  Size:        $([math]::Round((Get-Item $ExeDst).Length / 1MB, 2)) MB"
