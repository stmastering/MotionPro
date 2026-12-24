param(
    [string[]]$Files = @(
        "Sony-a7III.ARW",
        "Fujifilm-X-T4.RAF"
    )
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$rawRoot = Join-Path $repoRoot "artifacts/raw-fixtures"
$outputRoot = Join-Path $repoRoot "artifacts/raw-smoke"
$manifestPath = Join-Path $repoRoot "fixtures/raw/manifest.json"
$cargoManifest = Join-Path $repoRoot "upstream/RapidRAW/src-tauri/Cargo.toml"

if (-not (Test-Path -LiteralPath $manifestPath)) {
    throw "RAW fixture manifest is missing: $manifestPath"
}
if (-not (Test-Path -LiteralPath $cargoManifest)) {
    throw "RapidRAW submodule is missing. Clone MotionPro with --recurse-submodules."
}

$manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
$fixtureByName = @{}
foreach ($fixture in $manifest.fixtures) {
    $fixtureByName[$fixture.file] = $fixture
}

New-Item -ItemType Directory -Force -Path $outputRoot | Out-Null
Write-Host "Headless decode mode: CPU fallback (no Tauri GPU context)"

foreach ($file in $Files) {
    if ([System.IO.Path]::GetFileName($file) -ne $file -or -not $fixtureByName.ContainsKey($file)) {
        throw "Unknown fixture '$file'. Choose a filename listed in fixtures/raw/manifest.json."
    }

    $fixture = $fixtureByName[$file]
    $input = Join-Path $rawRoot $fixture.file
    if (-not (Test-Path -LiteralPath $input -PathType Leaf)) {
        throw "Fixture not found: $input. Run scripts/fetch-raw-fixtures.ps1 first."
    }

    $actualHash = (Get-FileHash -LiteralPath $input -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualHash -ne $fixture.sha256.ToLowerInvariant()) {
        throw "Fixture checksum mismatch for $($fixture.file): expected $($fixture.sha256), got $actualHash."
    }

    $output = Join-Path $outputRoot ([System.IO.Path]::GetFileNameWithoutExtension($fixture.file) + ".png")
    Write-Host "Developing $($fixture.camera) [$($fixture.format)]"
    & cargo run --manifest-path $cargoManifest --release -- --raw-smoke $input $output
    if ($LASTEXITCODE -ne 0) {
        throw "RAW smoke decode failed for $($fixture.file) (exit $LASTEXITCODE)."
    }
}
