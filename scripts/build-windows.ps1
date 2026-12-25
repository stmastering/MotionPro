$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$AppEntry = Join-Path $RepoRoot "src-tauri/tauri.conf.json"

if (-not (Test-Path -LiteralPath $AppEntry)) {
    throw "MotionPro's own desktop app is not implemented yet. Refusing to package upstream/RapidRAW and label it as MotionPro."
}

throw "MotionPro root release packaging is not wired yet. Build only from the MotionPro-owned root application."
