# VerseKit — companion for Star Citizen.
# Copyright (C) 2026 Xharig
# SPDX-License-Identifier: GPL-3.0-only
#
# Builds the Touch Portal plugin as release and writes the plugin folder and the installable file VerseKit.tpp into
# the given folder (default: target\touchportal). The release build of VerseKit takes the file from there and puts it
# beside its program.
param([string]$Target = "")

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if ($Target -eq "") { $Target = Join-Path $root "target\touchportal" }
New-Item -ItemType Directory -Force -Path $Target | Out-Null

# Throttled while the game runs.
if (Get-Process -Name StarCitizen -ErrorAction SilentlyContinue) { $env:CARGO_BUILD_JOBS = "2" }

Push-Location $root
try {
    cargo build --release --locked -p versekit-touchportal
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
    $cargoTarget = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root "target" }
    $exe = Join-Path $cargoTarget "release\versekit-touchportal.exe"
    $run = Start-Process -FilePath $exe -ArgumentList @("--paket", $Target) -Wait -PassThru -NoNewWindow
    if ($run.ExitCode -ne 0) { throw "packing failed ($($run.ExitCode))" }
    $file = Join-Path $Target "VerseKit.tpp"
    if (-not (Test-Path $file)) { throw "no plugin file written" }
    $icons = Join-Path $Target "VerseKit-Icons.tpi"
    if (-not (Test-Path $icons)) { throw "no icon pack written" }
    $pages = "de", "en" | ForEach-Object { Join-Path $Target "VerseKit-Seiten-$_.tpz2" }
    foreach ($page in $pages) { if (-not (Test-Path $page)) { throw "no page file written: $page" } }
    Get-Item (@($file, $icons) + $pages) | Select-Object FullName, Length
} finally {
    Pop-Location
}
