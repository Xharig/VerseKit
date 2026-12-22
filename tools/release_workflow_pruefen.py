# -*- coding: utf-8 -*-
"""Prüft `.github/workflows/release.yml`: Die Anhänge eines Releases sind vollständig, geprüft und mit Herkunft versehen.

Aufruf:  python tools/release_workflow_pruefen.py              prüft release.yml
         python tools/release_workflow_pruefen.py --selbsttest  prüft die Prüfung (Gegenprobe: absichtliche Fehler)

Geprüft wird, ohne YAML-Bibliothek (nur die Schreibweise dieser Datei), im Job `release`:
1. `SHA256SUMS.txt` bekommt eine Zeile für Setup, `VerseKit.tpp` und AppImage (bloße Dateinamen), und die
   Zeilenzahl-Probe zählt genau diese;
2. Setup, `VerseKit.tpp`, AppImage und `SHA256SUMS.txt` stehen in der Herkunft (`subject-path`), in den Anhängen
   (`files:`) und in der Liste beim Nachprüfen (`files="…"`); ein Profil-ZIP gibt es nicht mehr (das Plugin bringt
   seine Profile selbst mit);
3. der Herkunftsnachweis läuft ohne `continue-on-error`, und kein Schritt fängt sein Scheitern ab
   (`steps.herkunft.outcome`): ab 5.3.0 installiert das Programm kein Update ohne ihn.
"""
import re
import sys
from pathlib import Path

WURZEL = Path(__file__).resolve().parent.parent
RELEASE = WURZEL / '.github' / 'workflows' / 'release.yml'
TPP = 'dateien/windows/VerseKit.tpp'
ANHAENGE = ('dateien/windows/VerseKit-Setup.exe', TPP, 'dateien/linux/VerseKit-x86_64.AppImage', 'SHA256SUMS.txt')


def job_release(text):
    """Der Text des Jobs `release` (ab `  release:` bis zum nächsten Job oder Dateiende)."""
    m = re.search(r'^  release:\n(.*?)(?=^  \S[^\n]*:\n|\Z)', text, re.M | re.S)
    return m.group(1) if m else ''


def block(text, schluessel):
    """Die Zeilen unter `schluessel: |` (eingerückter Block), ohne Leerzeichen am Rand."""
    m = re.search(r'^(\s*)' + re.escape(schluessel) + r':\s*\|\s*\n((?:\1\s+\S.*\n)+)', text, re.M)
    return [z.strip() for z in m.group(2).splitlines()] if m else []


def pruefe(text):
    """Die Funde als Liste von Texten; leer, wenn alles in Ordnung ist."""
    funde = []
    job = job_release(text)
    if not job:
        return ['release.yml hat keinen Job release']
    if 'profile-zip' in job or 'streamdeck_profile_zip' in job:
        funde.append('der Job release baut oder hängt noch ein Profil-ZIP an')
    summen = re.search(r'^\s*- name: Checksums\n(.*?)(?=^\s*- (?:name|uses):|\Z)', job, re.M | re.S)
    if not summen:
        funde.append('kein Schritt Checksums')
    else:
        s = summen.group(1)
        if not re.search(r'\(\s*cd dateien/windows && sha256sum VerseKit\.tpp\s*\)\s*>>\s*SHA256SUMS\.txt', s):
            funde.append('SHA256SUMS.txt bekommt keine Zeile für VerseKit.tpp')
        zahl = re.search(r'wc -l < SHA256SUMS\.txt\)"\s*=\s*"(\d+)"', s)
        zeilen = len(re.findall(r'sha256sum [^)]+\)\s*>>?\s*SHA256SUMS\.txt', s))
        if not zahl or int(zahl.group(1)) != zeilen:
            funde.append(f'die Zeilenzahl-Probe von SHA256SUMS.txt passt nicht zu den {zeilen} Prüfsummen')
    for schluessel, name in (('subject-path', 'Herkunft (subject-path)'), ('files', 'Anhänge (files:)')):
        liste = block(job, schluessel)
        for datei in ANHAENGE:
            if datei not in liste:
                funde.append(f'{datei} fehlt in {name}')
    nach = re.search(r'^\s*files="([^"]*)"', job, re.M)
    for datei in ANHAENGE:
        if not nach or datei not in nach.group(1).split():
            funde.append(f'{datei} fehlt in der Liste beim Nachprüfen (files="…")')
    nachweis = re.search(r'^\s*- name: Build provenance\n(.*?)(?=^\s*- (?:name|uses):|\Z)', job, re.M | re.S)
    if not nachweis or 'uses: actions/attest-build-provenance@' not in nachweis.group(1):
        funde.append('kein Schritt Build provenance mit actions/attest-build-provenance')
    elif re.search(r'^\s*continue-on-error:', nachweis.group(1), re.M):
        funde.append('der Herkunftsnachweis hat continue-on-error (ohne ihn installiert das Programm kein Update)')
    if 'steps.herkunft.outcome' in job:
        funde.append('ein Schritt fängt das Scheitern des Herkunftsnachweises ab')
    return funde


def selbsttest(text):
    """Die Gegenprobe: die echte Datei besteht, jeder absichtlich eingebaute Fehler wird gemeldet."""
    probleme = []
    if pruefe(text):
        probleme.append('die unveränderte release.yml besteht nicht: %s' % pruefe(text))
    fehler = {
        'ZIP wieder angehängt': ('      - name: Checksums\n', '      - name: Profil-ZIP\n        run: python3 tools/streamdeck_profile_zip.py profile-zip/x.zip\n\n      - name: Checksums\n'),
        'Zeilenzahl falsch': ('test "$(wc -l < SHA256SUMS.txt)" = "3"', 'test "$(wc -l < SHA256SUMS.txt)" = "4"'),
        'keine Prüfsumme der .tpp': ('          ( cd dateien/windows && sha256sum VerseKit.tpp ) >> SHA256SUMS.txt\n', ''),
        '.tpp nicht nachgeprüft': (f' {TPP} dateien/linux', ' dateien/linux'),
        'AppImage nicht in der Herkunft': ('            dateien/linux/VerseKit-x86_64.AppImage\n            SHA256SUMS.txt\n\n      # A fault of GitHub',
                                           '            SHA256SUMS.txt\n\n      # A fault of GitHub'),
        'Herkunft mit continue-on-error': ('        id: herkunft\n', '        id: herkunft\n        continue-on-error: true\n'),
        'Herkunft fehlt': ('        uses: actions/attest-build-provenance@', '        uses: actions/fremd@'),
        'alte Warnung statt Abbruch': (
            '      # A fault of GitHub during the upload',
            '      - name: Build provenance failed\n'
            "        if: steps.herkunft.outcome == 'failure'\n"
            '        run: |\n'
            '          echo "::warning title=Build provenance::No build provenance for $TAG - the release goes out without it"\n'
            '\n'
            '      # A fault of GitHub during the upload'),
        'AppImage nicht angehängt': ('            dateien/linux/VerseKit-x86_64.AppImage\n            SHA256SUMS.txt\n\n      # Every attachment',
                                     '            SHA256SUMS.txt\n\n      # Every attachment'),
        'AppImage nicht nachgeprüft': (' dateien/linux/VerseKit-x86_64.AppImage SHA256SUMS.txt"', ' SHA256SUMS.txt"'),
    }
    for name, (alt, neu) in fehler.items():
        if text.count(alt) != 1:
            probleme.append('Gegenprobe „%s“: die Stelle steht nicht genau einmal in release.yml (Selbsttest veraltet)' % name)
        elif not pruefe(text.replace(alt, neu, 1)):
            probleme.append('Gegenprobe „%s“ wird NICHT gemeldet' % name)
    return probleme


def main():
    sys.stdout.reconfigure(encoding='utf-8')  # type: ignore[attr-defined]
    text = RELEASE.read_text(encoding='utf-8')
    if sys.argv[1:] == ['--selbsttest']:
        probleme = selbsttest(text)
        for t in probleme:
            print('FEHLER:', t)
        print('Selbsttest bestanden.' if not probleme else 'Selbsttest NICHT bestanden.')
        return 1 if probleme else 0
    funde = pruefe(text)
    for t in funde:
        print('::error::' + t)
    print('release.yml: %s' % ('in Ordnung' if not funde else '%d Funde' % len(funde)))
    return 1 if funde else 0


if __name__ == '__main__':
    sys.exit(main())
