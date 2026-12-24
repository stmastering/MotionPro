$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$Upstream = Join-Path $RepoRoot "upstream/RapidRAW"

if (-not (Test-Path (Join-Path $Upstream "package.json"))) {
    git -C $RepoRoot submodule update --init --recursive
}

Push-Location $Upstream
try {
    if (-not (Test-Path "node_modules")) {
        npm ci
    }
    npm run start
}
finally {
    Pop-Location
}
