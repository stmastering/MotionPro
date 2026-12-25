$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path (Join-Path $RepoRoot "src-tauri/tauri.conf.json"))) {
    throw "MotionPro desktop host is missing from src-tauri."
}

Push-Location $RepoRoot
try {
    if (-not (Test-Path "node_modules")) {
        npm install --no-audit --no-fund
    }
    npm run desktop:dev
}
finally {
    Pop-Location
}
