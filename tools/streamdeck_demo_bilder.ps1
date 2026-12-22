# SPDX-License-Identifier: GPL-3.0-only
# Takes the pictures of the clickable Stream Deck for the start page (assets/deck/*.png, German and English)
# with a headless browser, so no window opens. The site has to be served locally first:
#   py <webseiten-basis>/werkzeuge/csp-testserver.py . 8766
param([string]$Server = "http://localhost:8766", [string]$Firefox = "C:\Program Files\Mozilla Firefox\firefox.exe")
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
# an own, empty profile: a Firefox that is already running stays untouched
$profileDir = Join-Path ([IO.Path]::GetTempPath()) "versekit-deck-bilder"
New-Item -ItemType Directory -Force $profileDir | Out-Null
$pictures = @(
    @{ name = "ausschnitt-flug"; page = "Flug%2FFlug"; colour = 0 },
    @{ name = "ausschnitt-bergbau"; page = "Arbeit%2FBergbau"; colour = 6 },
    @{ name = "ausschnitt-zu-fuss"; page = "Zu%20Fu%C3%9F%2FK%C3%B6rper"; colour = 1 })
foreach ($language in @(@{ path = ""; end = "" }, @{ path = "en/"; end = "-en" })) {
    foreach ($picture in $pictures) {
        $file = Join-Path $root "assets\deck\$($picture.name)$($language.end).png"
        $address = "$Server/$($language.path)streamdeck/demo/?bild=1&seite=$($picture.page)&farbe=$($picture.colour)"
        $arguments = "--headless", "--no-remote", "--profile", "`"$profileDir`"", "--window-size=1085,553",
            "--screenshot", "`"$file`"", "`"$address`""
        Start-Process -FilePath $Firefox -ArgumentList $arguments -Wait
        Write-Output "$($picture.name)$($language.end): $((Get-Item $file).Length) bytes"
    }
}
