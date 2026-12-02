# Holt die volle Namensdatei (versekit.pdb mit Zeilen) eines Releases aus dem Lauf, der das Release gebaut hat
# (Lauf-Datei „symbole“ des Ablaufs release.yml, 90 Tage aufgehoben), und legt sie in den Ordner des Archivs:
#   <Ziel>\<Version>\versekit.pdb
# Das Setup trägt nur die kleine Datei mit den Funktionsnamen; die Zeilen eines Hänger-Berichts löst
# tools/haenger_zeilen.ps1 mit dieser Datei auf. Nach jedem Release einmal ausführen (vor Ablauf der 90 Tage), am
# besten als Schritt des Skills „release“.
#
# Aufruf:  pwsh tools/symbole_holen.ps1 -Tag v5.8.3 -Ziel "\\NAS\...\VerseKit\Symbole"
# Braucht die GitHub-Anmeldung der Kommandozeile (`gh auth status`). Ein vorhandener Ordner der Version wird nicht
# überschrieben.

param(
    [Parameter(Mandatory)][string]$Tag,
    [Parameter(Mandatory)][string]$Ziel,
    [string]$Repo = 'Xharig/VerseKit'
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$version = $Tag.TrimStart('v')
$ordner = Join-Path $Ziel $version
if (Test-Path -LiteralPath (Join-Path $ordner 'versekit.pdb')) {
    Write-Host "Schon da: $ordner\versekit.pdb"
    return
}

# Der Lauf eines Tags trägt den Tag als Zweig; der jüngste erfolgreiche Lauf ist der des Releases.
$laeufe = gh run list -R $Repo --workflow release.yml --branch $Tag --status success --limit 5 --json databaseId,createdAt | ConvertFrom-Json
if (-not $laeufe) { throw "Kein erfolgreicher Lauf von release.yml für $Tag gefunden." }
$lauf = ($laeufe | Sort-Object createdAt -Descending | Select-Object -First 1).databaseId
Write-Host "Lauf $lauf von $Tag"

New-Item -ItemType Directory -Force -Path $ordner | Out-Null
gh run download $lauf -R $Repo -n symbole -D $ordner
if (-not (Test-Path -LiteralPath (Join-Path $ordner 'versekit.pdb'))) { throw "versekit.pdb fehlt in $ordner" }
$groesse = (Get-Item -LiteralPath (Join-Path $ordner 'versekit.pdb')).Length
Write-Host ("Abgelegt: {0}\versekit.pdb ({1:N0} Bytes)" -f $ordner, $groesse)
