$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$AppEntry = Join-Path $RepoRoot "src-tauri/tauri.conf.json"

if (-not (Test-Path -LiteralPath $AppEntry)) {
    throw "MotionPro's own desktop app is not implemented yet. Refusing to launch upstream/RapidRAW as a substitute."
}

throw "MotionPro root launcher is not wired yet. Implement the root-owned frontend and Tauri host before enabling this command."
