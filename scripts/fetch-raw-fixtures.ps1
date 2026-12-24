param(
    [string]$Destination = (Join-Path $PSScriptRoot "..\\artifacts\\raw-fixtures")
)

$ErrorActionPreference = "Stop"

$fixtures = @(
    @{
        Name = "Sony-a7III.ARW"
        Url = "https://github.com/tellodaniel/revelraw-sample-raw-files/releases/download/v1/Sony-a7III.ARW"
        Sha256 = "250784580ea527442c09004417bb0eead484f2bf3ee8f9121a776ac65bb50d0f"
    },
    @{
        Name = "Fujifilm-X-T4.RAF"
        Url = "https://github.com/tellodaniel/revelraw-sample-raw-files/releases/download/v1/Fujifilm-X-T4.RAF"
        Sha256 = "871836938ffa695f4c41765ddb107c2703ce755f7f3ced7e10f9e04746f1734e"
    }
)

$Destination = [System.IO.Path]::GetFullPath($Destination)
New-Item -ItemType Directory -Force -Path $Destination | Out-Null

foreach ($fixture in $fixtures) {
    $target = Join-Path $Destination $fixture.Name

    if (-not (Test-Path -LiteralPath $target)) {
        Write-Host "Downloading $($fixture.Name)..."
        Invoke-WebRequest -Uri $fixture.Url -OutFile $target
    }

    $actual = (Get-FileHash -LiteralPath $target -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $fixture.Sha256) {
        Remove-Item -LiteralPath $target -Force
        throw "SHA-256 mismatch for $($fixture.Name): expected $($fixture.Sha256), got $actual"
    }

    Write-Host "Verified $($fixture.Name) ($actual)"
}

Write-Host "RAW fixtures ready in $Destination"
