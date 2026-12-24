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
$reportPath = Join-Path $outputRoot "report.json"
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
$results = [System.Collections.ArrayList]::new()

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
    $commandOutput = & cargo run --manifest-path $cargoManifest --release -- --raw-smoke $input $output 2>&1
    $exitCode = $LASTEXITCODE
    $commandOutput | ForEach-Object { Write-Host "$_" }
    if ($exitCode -ne 0) {
        throw "RAW smoke decode failed for $($fixture.file) (exit $exitCode)."
    }

    $smokeLine = $commandOutput | Where-Object { "$_" -match '^RAW_SMOKE ' } | Select-Object -Last 1
    $pattern = 'size=(?<width>\d+)x(?<height>\d+)\s+finite=(?<finite>\d+)/(?<samples>\d+)\s+min=(?<min>-?[\d.]+)\s+max=(?<max>-?[\d.]+)\s+mean=(?<mean>-?[\d.]+)\s+above_one=(?<aboveOne>\d+)\s+elapsed_ms=(?<elapsedMs>\d+)'
    $match = [regex]::Match("$smokeLine", $pattern)
    if (-not $match.Success) {
        throw "RAW smoke completed but its metrics line could not be parsed for $($fixture.file)."
    }

    [void]$results.Add([ordered]@{
        fixture = $fixture.file
        camera = $fixture.camera
        format = $fixture.format
        sha256 = $actualHash
        output = [System.IO.Path]::GetFileName($output)
        width = [int]$match.Groups["width"].Value
        height = [int]$match.Groups["height"].Value
        finiteSamples = [long]$match.Groups["finite"].Value
        totalSamples = [long]$match.Groups["samples"].Value
        min = [double]::Parse($match.Groups["min"].Value, [Globalization.CultureInfo]::InvariantCulture)
        max = [double]::Parse($match.Groups["max"].Value, [Globalization.CultureInfo]::InvariantCulture)
        mean = [double]::Parse($match.Groups["mean"].Value, [Globalization.CultureInfo]::InvariantCulture)
        samplesAboveOne = [long]$match.Groups["aboveOne"].Value
        elapsedMs = [long]$match.Groups["elapsedMs"].Value
    })
}

$report = [ordered]@{
    generatedAtUtc = [DateTime]::UtcNow.ToString("o")
    decoderRevision = (git -C (Join-Path $repoRoot "upstream/RapidRAW") rev-parse HEAD).Trim()
    mode = "CPU fallback (headless; no Tauri GPU context)"
    fixtures = @($results.ToArray())
}
$report | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $reportPath -Encoding utf8
Write-Host "RAW smoke report: $reportPath"
