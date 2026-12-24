param(
    [switch]$SkipNpmInstall
)

$ErrorActionPreference = "Stop"

if (-not $IsWindows -and $env:OS -ne "Windows_NT") {
    throw "MotionPro's packaged desktop build is currently supported on Windows only."
}

$RepoRoot = Split-Path -Parent $PSScriptRoot
$Upstream = Join-Path $RepoRoot "upstream/RapidRAW"
$PackageJson = Join-Path $Upstream "package.json"
$CargoManifest = Join-Path $Upstream "src-tauri/Cargo.toml"

foreach ($command in @("git", "node", "npm", "cargo", "rustup")) {
    if (-not (Get-Command $command -ErrorAction SilentlyContinue)) {
        throw "Required command '$command' was not found. Install the Windows development prerequisites."
    }
}

if (-not (Test-Path -LiteralPath $PackageJson) -or -not (Test-Path -LiteralPath $CargoManifest)) {
    Write-Host "Initializing the pinned RapidRAW submodule..."
    git -C $RepoRoot submodule update --init --recursive
}

if (-not (Test-Path -LiteralPath $PackageJson) -or -not (Test-Path -LiteralPath $CargoManifest)) {
    throw "The pinned upstream source is unavailable at upstream/RapidRAW."
}

$nodeVersion = [version]((node --version).Trim().TrimStart("v"))
if ($nodeVersion -lt [version]"22.13.0") {
    throw "Node.js 22.13 or newer is required; found $nodeVersion."
}

$target = "x86_64-pc-windows-msvc"
$BundleRoot = Join-Path $Upstream "src-tauri/target/$target/release/bundle"
$installedTargets = rustup target list --installed
if ($installedTargets -notcontains $target) {
    Write-Host "Installing Rust target $target..."
    rustup target add $target
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to install Rust target $target."
    }
}

Push-Location $Upstream
try {
    if (-not $SkipNpmInstall) {
        Write-Host "Installing locked frontend dependencies..."
        npm ci
        if ($LASTEXITCODE -ne 0) {
            throw "npm ci failed."
        }
    }

    Write-Host "Building MotionPro desktop bundles for Windows x64..."
    $previousCargoTarget = $env:CARGO_BUILD_TARGET
    try {
        $env:CARGO_BUILD_TARGET = $target
        npm run tauri -- build
        if ($LASTEXITCODE -ne 0) {
            throw "Tauri release build failed."
        }
    }
    finally {
        if ($null -eq $previousCargoTarget) {
            Remove-Item Env:CARGO_BUILD_TARGET -ErrorAction SilentlyContinue
        }
        else {
            $env:CARGO_BUILD_TARGET = $previousCargoTarget
        }
    }
}
finally {
    Pop-Location
}

if (Test-Path -LiteralPath $BundleRoot) {
    Write-Host "Build artifacts:"
    Get-ChildItem -LiteralPath $BundleRoot -Recurse -File |
        Where-Object { $_.Extension -in @(".exe", ".msi", ".nsis") } |
        ForEach-Object { Write-Host $_.FullName }
}
else {
    Write-Warning "Build completed, but no release bundle directory was found at $BundleRoot."
}
