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

if (-not (Test-Path $manifestPath)) {
    throw "RAW fixture manifest is missing: $manifestPath"
}
New-Item -ItemType Directory -Force -Path $outputRoot | Out-Null

$manifest = Get-Content $manifestPath -Raw | ConvertFrom-Json
foreach ($file in $Files) {
    $input = Join-Path $rawRoot $file
    if (-not (Test-Path $input)) {
        throw "Fixture not found: $input. Run scripts/fetch-raw-fixtures.ps1 first."
    }

    $output = Join-Path $outputRoot ([System.IO.Path]::GetFileNameWithoutExtension($file) + ".png")
    Write-Host "Developing $file -> $output"
    & cargo run --manifest-path (Join-Path $repoRoot "upstream/RapidRAW/src-tauri/Cargo.toml") --release -- --raw-smoke $input $output
    if ($LASTEXITCODE -ne 0) {
        throw "RAW smoke decode failed for $file (exit $LASTEXITCODE)."
    }
}
