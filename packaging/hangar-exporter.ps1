# VerseKit - fetches the Hangar-Exporter for the installer and checks it.
# Copyright (C) 2026 Xharig
# SPDX-License-Identifier: GPL-3.0-only
#
# Fills dist\erweiterung\ with the signed Firefox file of the Hangar-Exporter, its licence, its copyright
# notice and the address of its source. Stops with an error when anything does not match:
#   1. the SHA-256 of the file against the value written below (not against a file fetched with it),
#   2. every file in the package against its SHA-256 in META-INF/manifest.mf, and the manifest against
#      META-INF/mozilla.sf (no file missing, none added),
#   3. the signing certificate: the add-on id as subject, issued by Mozilla.
#
#   pwsh packaging\hangar-exporter.ps1                  fetch from the release and check
#   pwsh packaging\hangar-exporter.ps1 -Xpi <file>      check a file at hand
#   pwsh packaging\hangar-exporter.ps1 -Neueste         take over the newest release: checks its file and, only
#                                                       when all checks pass, writes $Version, $FileName and
#                                                       $Expected into this script (then commit it)
#   pwsh packaging\hangar-exporter.ps1 -SelfTest        the checks once with the real file and twice with a
#                                                       changed copy, which has to fail; -Neueste and the look for
#                                                       a newer release against a made-up release on disk
#
# The normal run also looks whether the releases hold a newer version than the one written below: it warns, in the
# release workflow (release.yml) it stops. When the look itself fails (network), it only warns.

param(
    [string]$Xpi = '',
    [string]$Out = (Join-Path $PSScriptRoot '..\dist\erweiterung'),
    [string]$Expected = '2423e7268c3375035e8ce838eed0d28e629b58a2f24672fb3b05232ad527f86f',
    [switch]$Neueste,
    # For the self-test: a file with the answer of the releases API, its download addresses being local files.
    [string]$Feed = '',
    [switch]$SelfTest
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
Add-Type -AssemblyName System.Security

$Version = '0.5.1'
$FileName = 'hangar_exporter-0.5.1.xpi'
$Release = "https://github.com/Drachennarr/Hangar-Exporter-Releases/releases/tag/v$Version"
$Download = "https://github.com/Drachennarr/Hangar-Exporter-Releases/releases/download/v$Version/$FileName"
$AddonId = 'hangar-exporter@dragonkeep.invalid'

function Get-Sha256Base64([byte[]]$Bytes) {
    [Convert]::ToBase64String([System.Security.Cryptography.SHA256]::HashData($Bytes))
}

function Read-Entry($Entry) {
    $stream = $Entry.Open()
    try {
        $memory = [System.IO.MemoryStream]::new()
        $stream.CopyTo($memory)
        return , $memory.ToArray()
    } finally {
        $stream.Dispose()
    }
}

# The `Name:` sections of a manifest as name -> SHA256-Digest.
function Read-Manifest([string]$Text) {
    $table = @{}
    foreach ($section in ($Text -replace "`r", '') -split "`n`n") {
        $name = $null
        $digest = $null
        foreach ($line in $section -split "`n") {
            if ($line.StartsWith('Name: ')) { $name = $line.Substring(6) }
            if ($line.StartsWith('SHA256-Digest: ')) { $digest = $line.Substring(15) }
        }
        if ($name) {
            if ($table.ContainsKey($name)) { throw "manifest.mf names $name twice" }
            $table[$name] = $digest
        }
    }
    return $table
}

# All checks on one file; throws at the first that fails.
function Test-Xpi([string]$Path, [string]$Want) {
    $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant()
    if ($actual -ne $Want.ToLowerInvariant()) {
        throw "SHA-256 of $Path is $actual, expected $Want"
    }
    $zip = [System.IO.Compression.ZipFile]::OpenRead($Path)
    try {
        $entries = @{}
        foreach ($entry in $zip.Entries) {
            if ($entry.FullName.EndsWith('/')) { continue }
            $entries[$entry.FullName] = $entry
        }
        foreach ($needed in 'META-INF/manifest.mf', 'META-INF/mozilla.sf', 'META-INF/mozilla.rsa', 'LICENSE', 'COPYRIGHT.txt') {
            if (-not $entries.ContainsKey($needed)) { throw "$needed is missing in the package" }
        }
        $manifestBytes = Read-Entry $entries['META-INF/manifest.mf']
        $manifest = Read-Manifest ([System.Text.Encoding]::UTF8.GetString($manifestBytes))
        $content = $entries.Keys | Where-Object { -not $_.StartsWith('META-INF/') }
        foreach ($name in $content) {
            if (-not $manifest.ContainsKey($name)) { throw "$name is not in manifest.mf" }
        }
        foreach ($name in $manifest.Keys) {
            if (-not $entries.ContainsKey($name)) { throw "$name of manifest.mf is missing in the package" }
            $digest = Get-Sha256Base64 (Read-Entry $entries[$name])
            if ($digest -ne $manifest[$name]) { throw "$name does not match its digest in manifest.mf" }
        }
        $sf = [System.Text.Encoding]::UTF8.GetString((Read-Entry $entries['META-INF/mozilla.sf']))
        $line = ($sf -replace "`r", '') -split "`n" | Where-Object { $_.StartsWith('SHA256-Digest-Manifest: ') } | Select-Object -First 1
        if (-not $line -or $line.Substring(24) -ne (Get-Sha256Base64 $manifestBytes)) {
            throw 'manifest.mf does not match mozilla.sf'
        }
        $cms = [System.Security.Cryptography.Pkcs.SignedCms]::new()
        $cms.Decode((Read-Entry $entries['META-INF/mozilla.rsa']))
        $signer = $cms.Certificates | Where-Object { $_.Subject -match [regex]::Escape("CN=$AddonId") } | Select-Object -First 1
        if (-not $signer) { throw "no certificate for $AddonId in mozilla.rsa" }
        if ($signer.Issuer -notmatch 'Mozilla') { throw "the certificate is not issued by Mozilla: $($signer.Issuer)" }
        return $manifest.Count
    } finally {
        $zip.Dispose()
    }
}

# The licence and the copyright notice from the checked package.
function Export-Entry([string]$Path, [string]$Name, [string]$Target) {
    $zip = [System.IO.Compression.ZipFile]::OpenRead($Path)
    try {
        [System.IO.File]::WriteAllBytes($Target, (Read-Entry ($zip.Entries | Where-Object { $_.FullName -eq $Name })))
    } finally {
        $zip.Dispose()
    }
}

function Get-Xpi {
    if ($Xpi) { return (Resolve-Path -LiteralPath $Xpi).Path }
    $folder = Join-Path ([System.IO.Path]::GetTempPath()) "versekit-hangar-exporter-$PID"
    New-Item -ItemType Directory -Force -Path $folder | Out-Null
    $target = Join-Path $folder $FileName
    Invoke-WebRequest -Uri $Download -OutFile $target -UseBasicParsing
    return $target
}

# The newest release as the API tells it.
function Get-NewestRelease {
    if ($Feed) { return Get-Content -Raw -LiteralPath $Feed | ConvertFrom-Json }
    $headers = @{ Accept = 'application/vnd.github+json'; 'User-Agent' = 'VerseKit-build' }
    if ($env:GITHUB_TOKEN) { $headers.Authorization = "Bearer $env:GITHUB_TOKEN" }
    return Invoke-RestMethod -Uri 'https://api.github.com/repos/Drachennarr/Hangar-Exporter-Releases/releases/latest' -Headers $headers -TimeoutSec 30
}

# The version of a release; only plain numbers, because it is written into this script.
function Get-ReleaseVersion($Info) {
    if ([string]$Info.tag_name -notmatch '\Av?(\d+(\.\d+){1,3})\z') { throw "unexpected tag '$($Info.tag_name)'" }
    return $Matches[1]
}

# Warns when the releases hold a newer version than the pinned one; in the release workflow it throws.
function Test-Newest {
    try {
        $newest = Get-ReleaseVersion (Get-NewestRelease)
    } catch {
        Write-Warning "could not look for a newer Hangar-Exporter: $($_.Exception.Message)"
        return
    }
    if ([version]$newest -le [version]$Version) { return }
    $text = "Hangar-Exporter $newest is out, $Version is pinned. Run: pwsh packaging/hangar-exporter.ps1 -Neueste"
    if ($env:GITHUB_WORKFLOW_REF -match '/release\.yml@') { throw $text }
    if ($env:GITHUB_ACTIONS) { Write-Host "::warning::$text" }
    Write-Warning $text
}

# Replaces the one line `$Pattern` matches (group 1 stays before, group 2 after the value).
function Set-Pinned([string]$Text, [string]$Pattern, [string]$Value) {
    $regex = [regex]::new($Pattern, 'Multiline')
    $found = $regex.Matches($Text).Count
    if ($found -ne 1) { throw "$found places match $Pattern, expected 1" }
    return $regex.Replace($Text, { param($m) $m.Groups[1].Value + $Value + $m.Groups[2].Value })
}

# Takes over the newest release. Writes this script only after every check has passed.
function Update-Pinned {
    $info = Get-NewestRelease
    $newest = Get-ReleaseVersion $info
    if ([version]$newest -le [version]$Version) {
        Write-Output "nothing to do: $Version is pinned, the newest release is $newest"
        return
    }
    $assets = @($info.assets | Where-Object { $_.name -like '*.xpi' })
    if ($assets.Count -ne 1) { throw "release $newest has $($assets.Count) .xpi files, expected 1" }
    $name = [string]$assets[0].name
    if ($name -notmatch '\A[A-Za-z0-9._-]+\.xpi\z') { throw "unexpected file name '$name'" }
    $folder = Join-Path ([System.IO.Path]::GetTempPath()) "versekit-hangar-neueste-$PID"
    New-Item -ItemType Directory -Force -Path $folder | Out-Null
    try {
        $file = Join-Path $folder $name
        if ($Feed) {
            Copy-Item -LiteralPath $assets[0].browser_download_url -Destination $file
        } else {
            Invoke-WebRequest -Uri "https://github.com/Drachennarr/Hangar-Exporter-Releases/releases/download/$($info.tag_name)/$name" -OutFile $file -UseBasicParsing
        }
        $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $file).Hash.ToLowerInvariant()
        $count = Test-Xpi $file $hash
        $zip = [System.IO.Compression.ZipFile]::OpenRead($file)
        try {
            $manifest = [System.Text.Encoding]::UTF8.GetString((Read-Entry $zip.GetEntry('manifest.json'))) | ConvertFrom-Json
        } finally {
            $zip.Dispose()
        }
        $id = $manifest.browser_specific_settings.gecko.id
        if (-not $id) { $id = $manifest.applications.gecko.id }
        if ($id -ne $AddonId) { throw "manifest.json names the add-on '$id', expected $AddonId" }
        if ($manifest.version -ne $newest) { throw "manifest.json says version $($manifest.version), the release $newest" }
        $text = [System.IO.File]::ReadAllText($PSCommandPath)
        $text = Set-Pinned $text '^(\$Version = '')[^'']*('')' $newest
        $text = Set-Pinned $text '^(\$FileName = '')[^'']*('')' $name
        $text = Set-Pinned $text '^(\s*\[string\]\$Expected = '')[0-9a-f]*('')' $hash
        [System.IO.File]::WriteAllText($PSCommandPath, $text, [System.Text.UTF8Encoding]::new($false))
        Write-Output "now pinned: $newest, $name, SHA-256 $hash ($count files checked). Commit the script."
    } finally {
        Remove-Item -Recurse -Force -LiteralPath $folder
    }
}

# -Neueste and the look for a newer release, run on a copy of this script against made-up releases.
function Test-NewestOffline([string]$Real, [string]$Folder) {
    $copy = Join-Path $Folder 'kopie.ps1'
    $feedFile = Join-Path $Folder 'release.json'
    $original = [System.IO.File]::ReadAllText($PSCommandPath)
    $older = Set-Pinned $original '^(\$Version = '')[^'']*('')' '0.0.1'
    $older = Set-Pinned $older '^(\$FileName = '')[^'']*('')' 'alt.xpi'
    $older = Set-Pinned $older '^(\s*\[string\]\$Expected = '')[0-9a-f]*('')' ('0' * 64)
    function Set-Feed([string]$Tag, [string]$Name, [string]$File) {
        @{ tag_name = $Tag; assets = @(@{ name = $Name; browser_download_url = $File }) } |
            ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $feedFile
    }
    $broken = Join-Path $Folder 'kaputt.xpi'
    $bytes = [System.IO.File]::ReadAllBytes($Real)
    [System.IO.File]::WriteAllBytes($broken, [byte[]]$bytes[0..($bytes.Length - 100)])
    # Each of these has to fail and leave the copy as it was.
    foreach ($bad in @(
            @{ what = 'broken file'; tag = "v$Version"; name = $FileName; file = $broken },
            @{ what = 'tag differs from manifest.json'; tag = 'v9.9.9'; name = $FileName; file = $Real },
            @{ what = 'file name with a quote'; tag = "v$Version"; name = "a'.xpi"; file = $Real })) {
        [System.IO.File]::WriteAllText($copy, $older)
        Set-Feed $bad.tag $bad.name $bad.file
        pwsh -NoProfile -File $copy -Neueste -Feed $feedFile *> $null
        if ($LASTEXITCODE -eq 0) { throw "counter-check: -Neueste passed with $($bad.what)" }
        if ([System.IO.File]::ReadAllText($copy) -cne $older) { throw "counter-check: -Neueste wrote with $($bad.what)" }
        Write-Output "-Neueste, $($bad.what): fails, script unchanged"
    }
    [System.IO.File]::WriteAllText($copy, $older)
    Set-Feed "v$Version" $FileName $Real
    pwsh -NoProfile -File $copy -Neueste -Feed $feedFile *> $null
    if ($LASTEXITCODE -ne 0 -or [System.IO.File]::ReadAllText($copy) -cne $original) {
        throw '-Neueste did not write the values of the release'
    }
    Write-Output '-Neueste, good release: writes version, file name and SHA-256'

    $before = $env:GITHUB_WORKFLOW_REF
    try {
        Set-Feed 'v999.0' $FileName $Real
        $env:GITHUB_WORKFLOW_REF = 'a/b/.github/workflows/release.yml@refs/tags/v1'
        $stopped = $false
        try { Test-Newest } catch { $stopped = $true }
        if (-not $stopped) { throw 'a newer release did not stop the release' }
        $env:GITHUB_WORKFLOW_REF = 'a/b/.github/workflows/beta.yml@refs/heads/x'
        $said = (Test-Newest 3>&1 6>$null) -join ' '
        if ($said -notmatch '999\.0 is out') { throw 'a newer release gave no warning' }
        Set-Content -LiteralPath $feedFile -Value 'not json'
        $env:GITHUB_WORKFLOW_REF = 'a/b/.github/workflows/release.yml@refs/tags/v1'
        $said = (Test-Newest 3>&1) -join ' '
        if ($said -notmatch 'could not look') { throw 'a failed look gave no warning' }
    } finally {
        $env:GITHUB_WORKFLOW_REF = $before
    }
    Write-Output 'newer release: stops the release, warns elsewhere; failed look: warns'
}

if ($Neueste) {
    Update-Pinned
    exit 0
}

if ($SelfTest) {
    $real = Get-Xpi
    $count = Test-Xpi $real $Expected
    Write-Output "real file: passes ($count files checked)"
    $folder = Join-Path ([System.IO.Path]::GetTempPath()) "versekit-hangar-gegenprobe-$PID"
    New-Item -ItemType Directory -Force -Path $folder | Out-Null
    try {
        # A changed byte at the end: the checksum written above has to fail.
        $changed = Join-Path $folder 'geaendert.xpi'
        $bytes = [System.IO.File]::ReadAllBytes($real)
        $bytes[$bytes.Length - 1] = $bytes[$bytes.Length - 1] -bxor 1
        [System.IO.File]::WriteAllBytes($changed, $bytes)
        $failed = $false
        try { Test-Xpi $changed $Expected | Out-Null } catch { $failed = $true; Write-Output "changed byte: fails ($($_.Exception.Message))" }
        if (-not $failed) { throw 'counter-check: a changed byte passed' }
        # A file in the package changed, with its own checksum given: the digests of the signature have to fail.
        $repacked = Join-Path $folder 'umgepackt.xpi'
        Copy-Item -LiteralPath $real -Destination $repacked
        $zip = [System.IO.Compression.ZipFile]::Open($repacked, 'Update')
        try {
            $entry = $zip.GetEntry('manifest.json')
            $text = [System.Text.Encoding]::UTF8.GetString((Read-Entry $entry)) + ' '
            $entry.Delete()
            $writer = [System.IO.StreamWriter]::new($zip.CreateEntry('manifest.json').Open())
            $writer.Write($text)
            $writer.Dispose()
        } finally {
            $zip.Dispose()
        }
        $own = (Get-FileHash -Algorithm SHA256 -LiteralPath $repacked).Hash
        $failed = $false
        try { Test-Xpi $repacked $own | Out-Null } catch { $failed = $true; Write-Output "changed file in the package: fails ($($_.Exception.Message))" }
        if (-not $failed) { throw 'counter-check: a changed file in the package passed' }
        $Feed = Join-Path $folder 'release.json'
        Test-NewestOffline $real $folder
    } finally {
        Remove-Item -Recurse -Force -LiteralPath $folder
    }
    Write-Output 'self-test passed'
    exit 0
}

Test-Newest
$source = Get-Xpi
$count = Test-Xpi $source $Expected
New-Item -ItemType Directory -Force -Path $Out | Out-Null
Get-ChildItem -LiteralPath $Out -File | Remove-Item -Force
Copy-Item -LiteralPath $source -Destination (Join-Path $Out "hangar-exporter-$Version.xpi")
Export-Entry $source 'LICENSE' (Join-Path $Out 'LICENSE.txt')
Export-Entry $source 'COPYRIGHT.txt' (Join-Path $Out 'COPYRIGHT.txt')
$note = @(
    "Hangar-Exporter $Version (Firefox), Copyright (C) 2026 Drachennarr, GPL-3.0-only.",
    "Quelle / Source: $Release",
    "SHA-256 ($FileName): $Expected",
    'Der Quelltext sind die lesbaren JavaScript-Dateien in der .xpi-Datei (ein ZIP-Archiv).',
    'The source code is the readable JavaScript files in the .xpi file (a ZIP archive).'
) -join "`r`n"
[System.IO.File]::WriteAllText((Join-Path $Out 'QUELLE.txt'), $note + "`r`n", [System.Text.UTF8Encoding]::new($false))
Write-Output "Hangar-Exporter $Version checked ($count files) and placed in $((Resolve-Path -LiteralPath $Out).Path)"
