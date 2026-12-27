# Minimal, zero-telemetry installer for testwash (Windows x86_64, PowerShell 5.1+).
# Verifies SHA256SUMS.txt before extracting the binary.
# Uninstall: Remove-Item "$env:LOCALAPPDATA\testwash\testwash.exe"
$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = "Echolonius/testwash"
$Version = if ($env:TESTWASH_VERSION) { $env:TESTWASH_VERSION } else { "latest" }
$InstallDir = if ($env:INSTALL_DIR) { $env:INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "testwash" }
$Asset = "testwash-windows-x86_64.zip"

$BaseUrl = if ($Version -eq "latest") {
    "https://github.com/$Repo/releases/latest/download"
} else {
    "https://github.com/$Repo/releases/download/$Version"
}

$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("testwash-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $Tmp | Out-Null

try {
    $ZipPath = Join-Path $Tmp $Asset
    $SumsPath = Join-Path $Tmp "SHA256SUMS.txt"

    Write-Host "Downloading $Asset..."
    Invoke-WebRequest -UseBasicParsing -Uri "$BaseUrl/$Asset" -OutFile $ZipPath
    Invoke-WebRequest -UseBasicParsing -Uri "$BaseUrl/SHA256SUMS.txt" -OutFile $SumsPath

    Write-Host "Verifying SHA256 checksum..."
    $Line = Get-Content $SumsPath | Where-Object { $_ -match [regex]::Escape($Asset) + '$' } | Select-Object -First 1
    if (-not $Line) { throw "Could not find checksum for $Asset in SHA256SUMS.txt" }
    $Expected = ($Line -split '\s+')[0].ToLowerInvariant()
    if ($Expected -notmatch '^[0-9a-f]{64}$') {
        throw "Invalid SHA256 checksum format for $Asset in SHA256SUMS.txt"
    }
    $Actual = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Expected -ne $Actual) {
        throw "Checksum mismatch! Expected $Expected, got $Actual"
    }

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Expand-Archive -LiteralPath $ZipPath -DestinationPath $Tmp -Force
    Copy-Item (Join-Path $Tmp "testwash.exe") (Join-Path $InstallDir "testwash.exe") -Force

    Write-Host "Installed testwash to $InstallDir\testwash.exe"
    Write-Host "Verify:    & '$InstallDir\testwash.exe' --demo"
    Write-Host "Uninstall: Remove-Item '$InstallDir\testwash.exe'"
} finally {
    Remove-Item -Recurse -Force -Path $Tmp -ErrorAction SilentlyContinue
}
