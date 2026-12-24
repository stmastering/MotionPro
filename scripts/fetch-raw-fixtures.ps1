param(
    [string]$Destination = (Join-Path $PSScriptRoot "..\artifacts\raw-fixtures"),
    [string]$Manifest = (Join-Path $PSScriptRoot "..\fixtures\raw\manifest.json")
)

$ErrorActionPreference = "Stop"
$Destination = [System.IO.Path]::GetFullPath($Destination)
$Manifest = [System.IO.Path]::GetFullPath($Manifest)

if (-not (Test-Path -LiteralPath $Manifest -PathType Leaf)) {
    throw "RAW fixture manifest not found: $Manifest"
}

$manifestData = Get-Content -LiteralPath $Manifest -Raw | ConvertFrom-Json
if (-not $manifestData.fixtures -or $manifestData.fixtures.Count -eq 0) {
    throw "RAW fixture manifest contains no fixtures."
}

New-Item -ItemType Directory -Force -Path $Destination | Out-Null

foreach ($fixture in $manifestData.fixtures) {
    if ([string]::IsNullOrWhiteSpace($fixture.file) -or
        [System.IO.Path]::GetFileName($fixture.file) -ne $fixture.file) {
        throw "Invalid fixture filename in manifest: '$($fixture.file)'"
    }
    if ([string]::IsNullOrWhiteSpace($fixture.sourceUrl) -or
        [string]::IsNullOrWhiteSpace($fixture.sha256) -or
        $fixture.sha256 -notmatch '^[0-9a-fA-F]{64}$') {
        throw "Fixture '$($fixture.file)' must define sourceUrl and a 64-character SHA-256."
    }

    $target = Join-Path $Destination $fixture.file
    if (-not (Test-Path -LiteralPath $target -PathType Leaf)) {
        Write-Host "Downloading $($fixture.file) from $($fixture.sourceUrl)..."
        Invoke-WebRequest -Uri $fixture.sourceUrl -OutFile $target
    }

    $actual = (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant()
    $expected = $fixture.sha256.ToLowerInvariant()
    if ($actual -ne $expected) {
        Remove-Item -LiteralPath $target -Force
        throw "SHA-256 mismatch for $($fixture.file): expected $expected, got $actual"
    }

    Write-Host "Verified $($fixture.file) [$($fixture.format)] - $actual"
}

Write-Host "RAW fixtures ready in $Destination"
