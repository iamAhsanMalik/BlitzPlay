<#
.SYNOPSIS
  One-command Windows Blitz Native + libmpv production build & NSIS installer packager.

.DESCRIPTION
  1. Locates an existing mpv-dev-x86_64 folder (vendor\mpv-dev or Downloads\mpv-dev-x86_64-*)
     or automatically downloads the latest shinchiro/mpv-winbuild-cmake mpv-dev-x86_64 archive.
  2. Creates MSVC-compatible mpv.lib / libmpv.lib import libraries from libmpv.dll.a.
  3. Temporarily stages libmpv-2.dll at repo root and registers it in Dioxus.toml [bundle].resources
     so NSIS/MSI installers place libmpv-2.dll directly beside blitzplay.exe (always restored on exit).
  4. Runs `dx bundle --windows --renderer native --features native,mpv-native --profile production`
     with opt-level='z' for minimum binary size, and also copies libmpv-2.dll next to the unpacked .exe.

.PARAMETER MpvDir
  Optional path to an already-extracted mpv-dev-x86_64 directory.

.PARAMETER SkipInstaller
  Build the styled standalone .exe + bundled assets without generating the NSIS setup installer.

.PARAMETER Run
  Launch blitzplay.exe immediately after the build succeeds.
#>
[CmdletBinding()]
param(
    [string]$MpvDir = "",
    [switch]$SkipInstaller,
    [switch]$Run
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Push-Location $RepoRoot

function Resolve-MpvDevDir {
    param([string]$ExplicitDir)

    if ($ExplicitDir -and (Test-Path (Join-Path $ExplicitDir "libmpv-2.dll"))) {
        return (Resolve-Path $ExplicitDir).Path
    }

    $vendorDir = Join-Path $RepoRoot "vendor\mpv-dev"
    if (Test-Path (Join-Path $vendorDir "libmpv-2.dll")) {
        return $vendorDir
    }

    # Reuse an already-downloaded mpv-dev-x86_64 folder from Downloads if available
    $downloads = Join-Path $env:USERPROFILE "Downloads"
    if (Test-Path $downloads) {
        $existing = Get-ChildItem $downloads -Directory -Filter "mpv-dev-x86_64-*" |
            Sort-Object LastWriteTime -Descending |
            Where-Object { Test-Path (Join-Path $_.FullName "libmpv-2.dll") } |
            Select-Object -First 1
        if ($existing) {
            Write-Host "Reusing existing mpv-dev from $($existing.FullName)" -ForegroundColor Cyan
            return $existing.FullName
        }
    }

    # Auto-download latest mpv-dev-x86_64 from shinchiro/mpv-winbuild-cmake
    Write-Host "Downloading latest mpv-dev-x86_64 from shinchiro/mpv-winbuild-cmake..." -ForegroundColor Cyan
    New-Item -ItemType Directory -Force -Path $vendorDir | Out-Null
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/shinchiro/mpv-winbuild-cmake/releases/latest" -Headers @{ "User-Agent" = "BlitzPlay-Builder" }
    $asset = $release.assets | Where-Object { $_.name -match '^mpv-dev-x86_64-[0-9].*\.7z$' } | Select-Object -First 1
    if (-not $asset) {
        throw "Could not find mpv-dev-x86_64-*.7z asset in latest shinchiro release."
    }

    $archivePath = Join-Path $vendorDir $asset.name
    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $archivePath

    $sevenZip = Get-Command 7z -ErrorAction SilentlyContinue
    if ($sevenZip) {
        & $sevenZip.Source x $archivePath "-o$vendorDir" -y | Out-Null
    } else {
        # Windows 11 built-in bsdtar supports .7z extraction
        tar -xf $archivePath -C $vendorDir
    }
    Remove-Item $archivePath -Force -ErrorAction SilentlyContinue

    if (-not (Test-Path (Join-Path $vendorDir "libmpv-2.dll"))) {
        throw "Extraction succeeded but libmpv-2.dll was not found in $vendorDir."
    }
    return $vendorDir
}

$dioxusTomlPath = Join-Path $RepoRoot "Dioxus.toml"
$originalDioxusToml = Get-Content $dioxusTomlPath -Raw
$stagedDll = Join-Path $RepoRoot "libmpv-2.dll"

try {
    $mpvPath = Resolve-MpvDevDir -ExplicitDir $MpvDir
    Write-Host "Using mpv-dev: $mpvPath" -ForegroundColor Green

    # Ensure MSVC import libraries exist
    $dllA = Join-Path $mpvPath "libmpv.dll.a"
    if (Test-Path $dllA) {
        if (-not (Test-Path (Join-Path $mpvPath "mpv.lib"))) {
            Copy-Item $dllA (Join-Path $mpvPath "mpv.lib") -Force
        }
        if (-not (Test-Path (Join-Path $mpvPath "libmpv.lib"))) {
            Copy-Item $dllA (Join-Path $mpvPath "libmpv.lib") -Force
        }
    }

    $env:LIB = "$mpvPath;$env:LIB"
    $env:INCLUDE = "$(Join-Path $mpvPath 'include');$env:INCLUDE"
    $env:PATH = "$mpvPath;$env:PATH"
    $env:CARGO_PROFILE_PRODUCTION_OPT_LEVEL = "z"

    # Stage libmpv-2.dll at repo root and inject into [bundle].resources so installers place it beside blitzplay.exe
    Copy-Item (Join-Path $mpvPath "libmpv-2.dll") $stagedDll -Force
    if ($originalDioxusToml -notmatch 'resources\s*=') {
        $patchedToml = $originalDioxusToml -replace '(?m)^(\[bundle\]\r?\n)', "`$1resources = [`"libmpv-2.dll`"]`r`n"
        Set-Content -Path $dioxusTomlPath -Value $patchedToml -NoNewline
    }

    $dxArgs = @(
        "bundle",
        "--windows",
        "--renderer", "native",
        "--features", "native,mpv-native",
        "--profile", "production",
        "--out-dir", "dist\native"
    )
    if (-not $SkipInstaller) {
        $dxArgs += @("--package-types", "nsis")
    }

    Write-Host "Running: dx $($dxArgs -join ' ')" -ForegroundColor Cyan
    & dx @dxArgs
    if ($LASTEXITCODE -ne 0) {
        throw "dx bundle failed with exit code $LASTEXITCODE"
    }

    # Also copy libmpv-2.dll beside the unpacked blitzplay.exe for instant local testing
    $exeFile = Get-ChildItem (Join-Path $RepoRoot "dist\native") -Recurse -Filter "blitzplay.exe" | Select-Object -First 1
    if ($exeFile) {
        Copy-Item (Join-Path $mpvPath "libmpv-2.dll") $exeFile.DirectoryName -Force
        $sizeMb = [Math]::Round($exeFile.Length / 1MB, 2)
        Write-Host "`nStandalone executable ready: $($exeFile.FullName) ($sizeMb MB)" -ForegroundColor Green
    }

    $installer = Get-ChildItem (Join-Path $RepoRoot "dist\native") -Recurse -Filter "*setup*.exe" | Select-Object -First 1
    if ($installer) {
        $instMb = [Math]::Round($installer.Length / 1MB, 2)
        Write-Host "Windows NSIS installer ready: $($installer.FullName) ($instMb MB)" -ForegroundColor Green
    }

    if ($Run -and $exeFile) {
        Write-Host "Launching BlitzPlay..." -ForegroundColor Cyan
        & $exeFile.FullName
    }
}
finally {
    # Always restore clean Dioxus.toml and remove temporary root DLL
    Set-Content -Path $dioxusTomlPath -Value $originalDioxusToml -NoNewline
    if (Test-Path $stagedDll) {
        Remove-Item $stagedDll -Force -ErrorAction SilentlyContinue
    }
    Pop-Location
}
