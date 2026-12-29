# Vane release packaging script (Windows x64)
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts/package_release.ps1
#     -> Builds clean fresh dist\Vane-Fresh\ + dist\VaneSetup-<ver>.exe +
#        dist\Vane-v<ver>-win64-setup.zip (containing VaneSetup-<ver>.exe,
#        LICENSE, THIRD_PARTY_NOTICES.md) + dist\SHA256SUMS.txt
#        while leaving your existing personal dist\Vane\ completely untouched.
#   powershell -ExecutionPolicy Bypass -File scripts/package_release.ps1 -UpdatePersonal
#     -> Also refreshes dist\Vane\ binaries (preserving dist\Vane\vane_state.json).

param(
    [switch]$UpdatePersonal
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$DistRoot = Join-Path $RepoRoot "dist"
$FreshDir = Join-Path $DistRoot "Vane-Fresh"
$PersonalDir = Join-Path $DistRoot "Vane"
$BinSrc = Join-Path $RepoRoot "target\release\vane-app.exe"
$WorkerSrc = Join-Path $RepoRoot "target\release\vEngineWorker.exe"
$SetupStubSrc = Join-Path $RepoRoot "target\release\VaneSetup.exe"
$IcoSrc = Join-Path $RepoRoot "crates\vane-app\assets\vane.ico"

if (-not (Test-Path $BinSrc)) {
    throw "Release binary not found at $BinSrc. Run cargo build --release -p vane-app -p vane-worker -p vane-setup first."
}

$LocalSdk = Join-Path $RepoRoot "runtime\cef_sdk"
$CefSrc = if ($env:CEF_PATH -and (Test-Path (Join-Path $env:CEF_PATH "libcef.dll"))) {
    $env:CEF_PATH
} elseif (Test-Path (Join-Path $LocalSdk "libcef.dll")) {
    $LocalSdk
} else {
    Join-Path $env:USERPROFILE ".local\share\cef"
}

function Sync-VaneBundle {
    param(
        [string]$TargetDir,
        [switch]$CleanProfile
    )
    New-Item -ItemType Directory -Force -Path $TargetDir | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $TargetDir "extensions") | Out-Null
    $CefDst = Join-Path $TargetDir "runtime\cef"
    New-Item -ItemType Directory -Force -Path $CefDst | Out-Null

    if ($CleanProfile) {
        $StateFile = Join-Path $TargetDir "vane_state.json"
        if (Test-Path $StateFile) { Remove-Item -Force $StateFile }
        $ProfileDir = Join-Path $TargetDir "profiles"
        if (Test-Path $ProfileDir) { Remove-Item -Recurse -Force $ProfileDir }
    }

    $ExeDst = Join-Path $TargetDir "Vane.exe"
    $WorkerDst = Join-Path $TargetDir "vEngineWorker.exe"
    $IcoDst = Join-Path $TargetDir "vane.ico"

    Copy-Item -Path $BinSrc -Destination $ExeDst -Force
    if (Test-Path $WorkerSrc) {
        Copy-Item -Path $WorkerSrc -Destination $WorkerDst -Force
    }
    if (Test-Path $IcoSrc) {
        Copy-Item -Path $IcoSrc -Destination $IcoDst -Force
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
    }
}

# Always build clean fresh bundle (never touches dist\Vane\ unless -UpdatePersonal is set)
Sync-VaneBundle -TargetDir $FreshDir -CleanProfile
$FreshExe = Join-Path $FreshDir "Vane.exe"
$FreshWorker = Join-Path $FreshDir "vEngineWorker.exe"
$FreshIco = Join-Path $FreshDir "vane.ico"
$VerInfo = (Get-Item $FreshExe).VersionInfo
$ProdVer = $VerInfo.ProductVersion
Write-Host "Packaged Clean Fresh: $FreshExe"
Write-Host "  Product:     $($VerInfo.ProductName)"
Write-Host "  FileVersion: $($VerInfo.FileVersion)"
Write-Host "  ProdVersion: $ProdVer"
Write-Host "  Size:        $([math]::Round((Get-Item $FreshExe).Length / 1MB, 2)) MB"
if (Test-Path $FreshWorker) {
    $WVer = (Get-Item $FreshWorker).VersionInfo
    Write-Host "Packaged Clean Fresh: $FreshWorker (v$($WVer.FileVersion), $([math]::Round((Get-Item $FreshWorker).Length / 1MB, 2)) MB)"
}

if ($UpdatePersonal) {
    Sync-VaneBundle -TargetDir $PersonalDir
    Write-Host "Refreshed Personal Bundle: $(Join-Path $PersonalDir 'Vane.exe') (state preserved)"
} else {
    Write-Host "Preserved Personal Bundle: $PersonalDir (untouched)"
}

# Build standalone self-extracting VaneSetup-<ver>.exe from clean fresh binaries
if (Test-Path $SetupStubSrc) {
    $StageDir = Join-Path $DistRoot "_sfx_stage"
    $PayloadZip = Join-Path $DistRoot "_sfx_payload.zip"
    $SetupOut = Join-Path $DistRoot "VaneSetup-$ProdVer.exe"
    if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
    if (Test-Path $PayloadZip) { Remove-Item -Force $PayloadZip }
    if (Test-Path $SetupOut) { Remove-Item -Force $SetupOut }
    New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

    Copy-Item -Path $FreshExe -Destination (Join-Path $StageDir "Vane.exe") -Force
    if (Test-Path $FreshWorker) {
        Copy-Item -Path $FreshWorker -Destination (Join-Path $StageDir "vEngineWorker.exe") -Force
    }
    if (Test-Path $FreshIco) {
        Copy-Item -Path $FreshIco -Destination (Join-Path $StageDir "vane.ico") -Force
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

    $ZipStage = Join-Path $DistRoot "_zip_stage"
    $ZipOut = Join-Path $DistRoot "Vane-v$ProdVer-win64-setup.zip"
    if (Test-Path $ZipStage) { Remove-Item -Recurse -Force $ZipStage }
    if (Test-Path $ZipOut) { Remove-Item -Force $ZipOut }
    New-Item -ItemType Directory -Force -Path $ZipStage | Out-Null

    Copy-Item -Path $SetupOut -Destination (Join-Path $ZipStage "VaneSetup-$ProdVer.exe") -Force
    $LicenseSrc = Join-Path $RepoRoot "LICENSE"
    if (Test-Path $LicenseSrc) {
        Copy-Item -Path $LicenseSrc -Destination (Join-Path $ZipStage "LICENSE") -Force
    }
    $NoticesSrc = Join-Path $RepoRoot "THIRD_PARTY_NOTICES.md"
    if (Test-Path $NoticesSrc) {
        Copy-Item -Path $NoticesSrc -Destination (Join-Path $ZipStage "THIRD_PARTY_NOTICES.md") -Force
    }

    Compress-Archive -Path (Join-Path $ZipStage "*") -DestinationPath $ZipOut -CompressionLevel Optimal -Force
    Remove-Item -Recurse -Force $ZipStage

    $ZipHash = (Get-FileHash -Path $ZipOut -Algorithm SHA256).Hash.ToLowerInvariant()
    $ExeHash = (Get-FileHash -Path $SetupOut -Algorithm SHA256).Hash.ToLowerInvariant()
    $Sums = "$ZipHash  Vane-v$ProdVer-win64-setup.zip`n$ExeHash  VaneSetup-$ProdVer.exe`n"
    $SumPath = Join-Path $DistRoot "SHA256SUMS.txt"
    [System.IO.File]::WriteAllText($SumPath, $Sums, [System.Text.UTF8Encoding]::new($false))

    $SetupVer = (Get-Item $SetupOut).VersionInfo
    Write-Host "Packaged: $SetupOut"
    Write-Host "  FileVersion: $($SetupVer.FileVersion)"
    Write-Host "  Size:        $([math]::Round((Get-Item $SetupOut).Length / 1MB, 2)) MB"
    Write-Host "  SHA256:      $ExeHash"
    Write-Host "Packaged: $ZipOut"
    Write-Host "  Size:        $([math]::Round((Get-Item $ZipOut).Length / 1MB, 2)) MB"
    Write-Host "  SHA256:      $ZipHash"
    Write-Host "Wrote:    $SumPath"
} else {
    Write-Warning "VaneSetup stub not found at $SetupStubSrc (skipping SFX build)."
}
