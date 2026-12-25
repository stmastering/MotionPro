$ErrorActionPreference = "Stop"

if (-not $IsWindows -and $env:OS -ne "Windows_NT") {
    throw "MotionPro desktop packaging is supported on Windows only for the first release."
}

$RepoRoot = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path (Join-Path $RepoRoot "src-tauri/tauri.conf.json"))) {
    throw "MotionPro's own Tauri host is missing from src-tauri."
}

foreach ($command in @("node", "npm", "cargo", "rustup")) {
    if (-not (Get-Command $command -ErrorAction SilentlyContinue)) {
        throw "Required command '$command' was not found."
    }
}

$target = "x86_64-pc-windows-msvc"
rustup target add $target
Push-Location $RepoRoot
$previousTarget = $env:CARGO_BUILD_TARGET
try {
    if (-not (Test-Path "node_modules")) {
        npm install --no-audit --no-fund
    }
    $env:CARGO_BUILD_TARGET = $target
    npm run desktop:build
}
finally {
    if ($null -eq $previousTarget) {
        Remove-Item Env:CARGO_BUILD_TARGET -ErrorAction SilentlyContinue
    } else {
        $env:CARGO_BUILD_TARGET = $previousTarget
    }
    Pop-Location
}
