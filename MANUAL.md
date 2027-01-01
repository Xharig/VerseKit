# VerseKit: Handbuch

**Deutsch** · [English](MANUAL.en.md) · [Zurück zur Übersicht](README.md)

Hier steht das Technische: wie VerseKit Baupläne erkennt, welche Dateien es anlegt und was sich von Hand einstellen lässt. Zum Benutzen brauchst du nichts davon, der Assistent und die Einstellungen im Programm reichen.

## So arbeitet VerseKit

1. **Beim Start** sieht VerseKit die aufgehobenen Logs vergangener Sitzungen durch (`logbackups/`) und übernimmt alles Gefundene still in deinen Bestand. Wer ohne laufendes VerseKit gespielt hat, verliert also nichts. Diese Baupläne werden **nicht** als neu gemeldet. Reichen die Sicherungen nicht weit genug zurück, sagt VerseKit das als <img src="assets/symbole/16/hinweiszeile-grau.png" width="16" alt="">-Zeile, statt eine unvollständige Liste als vollständig auszugeben.
2. **Im Hintergrund** wird die **`Game.log`** gelesen, alle 3 Sekunden, einstellbar. Schreibt das Spiel beim Freischalten `Added notification "Bauplan erhalten: <Name>: "`, steht der Bauplan **sofort** in der Liste (<img src="assets/symbole/16/bestaetigt-gruen.png" width="16" alt="">) und im Bestand. Eine Zwischenstufe gibt es nicht: Was in der `Game.log` steht, steht im Spiel. Da ist nichts zu bestätigen.
3. Jede neue Zeile wird oben eingefügt (Name · Art · `M/1/A` · Uhrzeit) und ein kurzer Ton gespielt.
   - **Einmal pro Minute** wird der Craftbar-Katalog geprüft. Ist er gewachsen, hat CIG mit einem Patch etwas **neu craftbar** gemacht, und es erscheint eine blaue Zeile. Das hat nichts mit deinem Freischalt-Stand zu tun. Der Vergleichsstand liegt als `catalog-seen.json` im eigenen Ordner und überlebt Neustarts. Beim allerersten Start wird nur die Basis gesetzt.
4. **Art, Größe, Gütegrad und Klasse** liest VerseKit aus den Spieldaten deiner eigenen Installation, gegengeprüft mit scmdb.net. Wo sich die Spieldaten nicht lesen lassen, springt scmdb.net ein. Über allem stehen deine eigenen Korrekturen aus `bp-overrides.json`.
5. **Dein Bestand** wächst dabei mit und bleibt in `bestand.json` erhalten, mit Vermerk, woher jeder Bauplan stammt (Log, Nachlese, Import). Das ist die Liste „welche habe ich“.

> **Warum direkt aus der Log?** Wer selbst mitliest, ist in Sekunden dran und braucht dafür niemanden dazwischen.

Überwachte Dateien:

```text
…\StarCitizen\LIVE\Game.log                 (Spiel, die eigentliche Quelle)
…\StarCitizen\LIVE\logbackups\             (frühere Sitzungen, beim Start nachgelesen)
```

Eigene Dateien (Bestand, Einstellungen, Zwischenspeicher) liegen in einem eigenen Ordner unter *Dokumente*. Wo genau, zeigt **Einstellungen → Spiel & Daten → Installation & Pfade**. Dort lässt er sich auch verlegen. Für einen einzelnen Start geht das ebenso mit der Umgebungsvariablen `VERSEKIT_HOME`.

### Spielsprache

Die Bauplan-Meldung im Log ist übersetzt, und VerseKit **findet selbst heraus**, wie sie in deinem Client lautet. Es kennt über 700 Bauplan-Namen. Steht in einer Logzeile einer davon, ist der Text davor die gesuchte Formulierung. Das klappt auch bei Sprachen, die niemand vorgesehen hat: Französisch und Spanisch genauso wie Englisch.

Deutsch und Englisch sind zusätzlich fest hinterlegt, und wer möchte, trägt eigene in `phrasen.json` im eigenen Ordner ein:

```json
{ "phrasen": ["Blueprint Received"] }
```

### Eigene Pfade eintragen

Liegt Star Citizen nicht an einer der üblichen Stellen, trägst du den Ordner selbst ein, in `einstellungen.json` im eigenen Ordner:

```json
{
  "spiel_ordner": "D:\\Spiele\\StarCitizen\\LIVE"
}
```

In `spiel_ordner` gehört der Ordner des Spiels (meist `LIVE`). Die `Game.log` muss noch nicht darin liegen: Das Spiel legt sie beim ersten Start an. Ein leeres Feld heißt „bitte suchen“. Nach dem Ändern VerseKit neu starten.

> Findet VerseKit das Spiel nicht, legt es diese Datei beim Start **von selbst** an und sagt dir, wo sie liegt. Du musst sie nicht von Hand erzeugen. In der Datei stehen bei jedem Feld die Orte, an denen gesucht wurde. Dieselben nennt auch das Fenster. So siehst du, wie so ein Pfad auf deinem System aussieht, statt ihn raten zu müssen.

### Windows und Linux nebeneinander? Ein Ordner für beide

Wer denselben Rechner mal unter Windows und mal unter Linux startet, führt sonst **zwei getrennte Bauplan-Bestände** und merkt es nicht. Jedes System liest die Spiel-Logs, die es gerade sieht, und schreibt in seinen eigenen Ordner unter *Dokumente*. Erst Monate später fällt auf, dass auf der einen Seite Baupläne fehlen.

**Die Lösung ist eine Einstellung, kein Abgleich:** Leg den Ordner für deine Daten auf eine Platte, die **beide Systeme sehen**, und stell ihn in beiden Systemen auf denselben Pfad, unter *Einstellungen → Spiel & Daten → Installation & Pfade → Ordner für deine Daten*. Linux liest NTFS, eine gemeinsame Datenplatte reicht also aus.

Danach gibt es nur **einen** Bestand. Es wird nichts kopiert und nichts abgeglichen, also kann auch nichts auseinanderlaufen oder sich überschreiben.

> Beim Umstellen fragt VerseKit, ob deine bisherigen Daten mitkommen sollen, und prüft jede kopierte Datei gegen das Original. Der alte Ordner bleibt vollständig liegen, gelöscht wird nichts.

Dasselbe funktioniert über **zwei Rechner**, wenn beide denselben Cloud- oder Netzwerkordner benutzen. ⚠️ Dort sollte allerdings immer nur ein VerseKit gleichzeitig laufen.

### Unter Linux

**Wo das Spiel gesucht wird.** In diesen Wine-Präfixen, jeweils unter `drive_c/Program Files`, `drive_c/Program Files (x86)` und `drive_c`:

| Woher | Ordner |
|---|---|
| lug-helper | `~/Games/star-citizen`, `~/Games/star-citizen-live` |
| Wine | `~/.wine` |
| Lutris | `~/.local/share/lutris/prefixes/*`, als Flatpak `~/.var/app/net.lutris.Lutris/data/lutris/prefixes/*` |
| Bottles | `~/.local/share/bottles/bottles/*`, als Flatpak `~/.var/app/com.usebottles.bottles/data/bottles/bottles/*` |
| Eigene Ordner | `~/Games/*` |
| Heroic | `~/Games/Heroic/Prefixes/*`, mit Proton `…/pfx` |
| Steam mit Proton | `~/.local/share/Steam/steamapps/compatdata/*/pfx`, als Flatpak `~/.var/app/com.valvesoftware.Steam/data/Steam/steamapps/compatdata/*/pfx` |

Liegt dein Präfix woanders, trägst du den Ordner des Spiels im Assistenten oder in `spiel_ordner` ein (siehe oben).

**Startmenü.** *Einstellungen → Allgemein → Eintrag im Startmenü* legt `~/.local/share/applications/versekit.desktop` an (bzw. unter `$XDG_DATA_HOME`) und das Symbol daneben unter `icons/hicolor/256x256/apps/versekit.png`. Er startet die AppImage-Datei selbst, nicht den entpackten Zwischenordner. Ein Update zieht Name und Symbol eines vorhandenen Eintrags nach. Einen gelöschten legt es nicht wieder an. Der Eintrag der Vorgängerversion 4.x wird übernommen.

**Beim Anmelden starten** schreibt `~/.config/autostart/versekit.desktop` (bzw. unter `$XDG_CONFIG_HOME`). Schaltest du den Eintrag in den Einstellungen deines Desktops aus, zählt das als aus.

**Ton und Systemmeldung.** Der Signalton läuft über `canberra-gtk-play`, `paplay` oder `pw-play` mit den freedesktop-Klängen, je nachdem, was da ist. Ohne eines davon bleibt es still. Die Systemmeldung braucht `notify-send` (Paket `libnotify`). Fehlt es, sagt die Einstellung „hier nicht möglich“.

**Tastenkombination.** Unter X11 greift sie überall. Unter Wayland kann kein Programm eine Taste für den ganzen Desktop belegen. VerseKit läuft dort über XWayland, und die Taste greift, solange das Spiel vorn ist. Für überall zeigt *Einstellungen → Overlay* unter der Tastenkombination einen fertigen Befehl, den du im System auf ein eigenes Kürzel legst (KDE Plasma: *Systemeinstellungen → Tastatur → Kurzbefehle → Neu hinzufügen → Befehl oder Skript*). Läuft VerseKit schon, öffnet der Befehl das Hauptfenster, statt VerseKit ein zweites Mal zu starten.

**Spieltasten über `/dev/uinput`.** Schickt VerseKit eine Spieltaste ins Spiel (etwa von einer Stream-Deck-Taste), geht sie über `/dev/uinput` wie von einer echten Tastatur, unter X11 und Wayland, auch in Wine und Proton. Unter X11 (auch XWayland) erkennt VerseKit, ob das Spiel vorn liegt. Dein Konto braucht dafür Schreibrecht auf `/dev/uinput`. Fehlt es, sagt das der Inspektor der Taste. Einmal einrichten, dann abmelden, wieder anmelden und VerseKit neu starten:

```
echo 'KERNEL=="uinput", GROUP="input", MODE="0660", OPTIONS+="static_node=uinput"' | sudo tee /etc/udev/rules.d/60-versekit-uinput.rules
sudo usermod -aG input $USER
sudo udevadm control --reload-rules && sudo udevadm trigger
```

**Nur unter Windows:** das Symbol in der Ablage neben der Uhr, der Bauplan-, der Raffinerie- und der Lager-Scan, das Lesen von FPS und Spielerzahl, Touch Portal und das Stream-Deck-Plugin. Der Signatur-Scanner läuft auch unter X11. Die Einstellungen sagen das an der jeweiligen Stelle.

### Auf bestimmte Gegenstände warten

Wartest du auf einen ganz bestimmten Bauplan, klick im Bauplan-Katalog auf den **Stern** neben seinem Namen. Über das Suchfeld findest du ihn in Sekunden, und der Filter **Merkliste** zeigt dir, worauf du gerade wartest.

Taucht ein beobachteter Bauplan auf, meldet VerseKit ihn auffällig in Gold mit einem Stern und eigenem Signalton und **hakt ihn auf der Merkliste ab**. Er bleibt dort stehen, damit der Bauplan-Fortschritt „Nur Merkliste“ ihn mitzählt. Über den Stern nimmst du ihn wieder herunter.

<details>
<summary>Für Fortgeschrittene: Muster statt Namen</summary>

Manchmal wartet man auf etwas, dessen genauen Namen es noch gar nicht gibt, etwa „irgendein Helm für den schweren Anzug“. Dafür kennt die `watchlist.json` im eigenen Ordner neben den angeklickten Namen auch **Muster**:

```json
{
  "namen": ["Attrition-5 Repeater"],
  "eintraege": [
    { "titel": "Helm für den schweren Anzug", "muster": ["manticore helmet"] },
    { "titel": "Kühler, egal welcher", "muster": ["cooler"] }
  ]
}
```

Ein Muster-Eintrag hat einen frei gewählten **Titel** (der steht später in der Meldung) und beliebig viele **Muster**, die kleingeschrieben als Teilstück gegen jeden neuen Katalog-Eintrag geprüft werden. `cooler` trifft also jeden Kühler, `manticore helmet` nur diesen einen.

Von Hand nötig ist das nicht: Für einen bestimmten Bauplan genügt der Stern in der Liste.

</details>

## Übersetzung des Spiels

Unter **Spiel-Einstellungen → Übersetzung** stellst du ein, welche Textdatei Star Citizen liest, für jeden installierten Kanal (LIVE, HOTFIX, PTU) getrennt. HOTFIX und PTU können der Hauptinstallation folgen.

- **Luftwerft:** Deutsch, Englisch, Französisch, Italienisch, Spanisch, Bayrisch (Spaß-Fassung), Niederländisch und Portugiesisch (Portugal, Brasilien), für LIVE und PTU. Neue Sprachen aus der Liste von Luftwerft erscheinen von selbst.
- **Dymerz:** Deutsch, Französisch, Italienisch, Spanisch, Portugiesisch (Brasilien) und Türkisch, für LIVE und HOTFIX.
- **StarStrings** (MrKraken): aufgeräumtes Englisch, für LIVE und PTU.
- **Englisch aus dem Spiel**, **Keine Übersetzung** oder eine **eigene Adresse** (Zip oder `global.ini`, nur `https://`, höchstens 80 MiB).

VerseKit holt neue Fassungen selbst. Vor dem Ersetzen werden bis zu drei frühere Textdateien aufgehoben, **Vorherige Textdatei zurückholen** bringt sie wieder. Änderungen gelten ab dem nächsten Spielstart. Mit **Keine Übersetzung** gibt es auch keine Angaben von VerseKit im Spiel.

## Angaben in den Spieltexten

Unter **Spiel-Einstellungen → Spiel → Spieltexte** schreibt VerseKit in die Texte des Spiels, jeder Teil einzeln abschaltbar:

- **Auftragstexte:** im Titel `[BP]`, auf Wunsch mit der nötigen Rufschwelle und, solange „Ruf-Belohnung im Auftragstitel“ an ist (von Haus aus an, abschaltbar), dahinter dem Ruf, den der Auftrag bringt, wie „+200/400/800 XP“, in der Beschreibung die Baupläne mit Kästchen für deinen Bestand, dazu Rang, Chance, Ruf, Belohnung, Wartezeit und teilbar oder wiederholbar.
- **Gegenstände:** Klasse, Größe und Gütegrad am Namen, unter der Beschreibung Bauplan, Herstellung und Werte ab Werk.
- **Ränge:** die Ruf-Stufen.

**Wieder entfernen** stellt die ursprünglichen Zeilen zeichengenau her.

## Handelsdaten von UEX

Preise, Terminals, Handelsrouten, Schiffe und Shop-Listen kommen von [UEX Corp](https://uexcorp.space) (`api.uexcorp.uk`). Ein Konto ist nicht nötig.

| Daten | Wie oft |
|---|---|
| Rohstoffpreise, Ankauf und Verkauf, Schiffe | einmal am Tag |
| Handelsrouten | alle 6 Stunden |
| Shop-Katalog, Warenkatalog, Lagerorte | je Spielstand |

Ohne Netz bleibt der alte Stand. Unter **Einstellungen → Verbindungen → Dienste** kannst du freiwillig einen eigenen **UEX-Token** eintragen (**Token bei UEX holen**, dort eine App anlegen und den Bearer-Token kopieren). Er liegt nur im Geheimnisspeicher des Systems, nie in Einstellungen, Sicherung oder Bericht, und geht nur an `api.uexcorp.uk`.

## Streamer-Modus

**Einstellungen → Allgemein → Datenschutz → Streamer-Modus**, ab Werk aus. VerseKit zeigt dann überall in seinen Fenstern, im Overlay und in Systemmeldungen „[Geschwärzt]“ statt Spielername, Account, Einheit und Orga-Mitgliedern, Ordnern und Pfaden, E-Mail-Adressen, Codes und Kennungen, auch Kontostand und Finanzzahlen. Die Kopfzeile zeigt „Streamer-Modus an“.

Er betrifft nur die Anzeige von VerseKit: Kopieren-Knöpfe und Dateien enthalten weiter den Klartext, das Spiel selbst und die Tasten von Stream Deck und Touch Portal bleiben, wie sie sind.

## Bergbau: Signatur-Tabelle

*Bergbau → Signatur-Tabelle* listet je Rohstoff den Scannerwert für 1 bis 4 Brocken, nach Gruppen: Erze, Asteroidentypen, Abbau mit Fahrzeug (ROC), von Hand (FPS) und Bergung. Ein Klick auf einen Spaltenkopf sortiert. „–“ heißt: so viele Brocken gibt es davon nicht.

Ins Suchfeld kommt ein Name oder der im Spiel gesehene Wert. Zum Wert stehen Rohstoff und Brockenzahl da, auch mehr als vier Brocken. Dabei gilt höchstens 0,05 % Abweichung (bei 8.540 also ±4), `~8540` sucht mit 10 %.

Die Werte sind dieselben, die die Signatursuche und der Mining-Scanner nutzen (Spieldaten und Bergbau-Daten). Für Bergung, und ohne gelesene Spieldaten auch für ROC und FPS, gilt ein fest hinterlegter Wert.

## Schutz der Spieldateien

Bevor VerseKit eine Datei des Spiels ändert (Belegung, `user.cfg`, `attributes.xml`, `global.ini`), liegt dreierlei bereit:

- die Kopie neben der Datei, die letzten zehn bleiben liegen,
- einmalig der Stand vor dem allerersten Schreiben als `<Datei>.versekit-vorher`, den nichts überschreibt,
- eine vollständige Sicherung im Datenordner (`auto-…-schreiben-…zip`, höchstens eine je zehn Minuten, die letzten fünf bleiben).

Lässt sich die Kopie nicht anlegen oder ist sie nicht so groß wie die Datei, schreibt VerseKit nichts und sagt dir, dass du die Schreibrechte des Ordners prüfen sollst. Sieht VerseKit in der Prozessliste, dass Star Citizen beendet ist, schreibt es 30 Sekunden nach dem letzten Schreiben der `Game.log` wieder in die Spieldateien. Ist die Prozessliste nicht lesbar, sind es 5 Minuten.

## Spieltelemetrie

VerseKit liest die offizielle Telemetrie von Star Citizen 5.0. Im Spiel schaltest du sie unter Esc → Optionen → Reiter „Komms, FOIP, VR & Head-Tracking“ → ganz unten ein. Das Kennwort (die Passphrase) nimmt VerseKit zuerst aus deinem Spielprofil. Einfügen musst du es nur, wenn das Spiel auf einem anderen Rechner läuft. Den Port übernimmt VerseKit aus der `user.cfg` (`grpc.client.server.port`). Unter *Einstellungen → Spiel & Daten* schreibt der Knopf „Telemetrie im Spiel einschalten“ die nötige Zeile in die `user.cfg`, nur auf deinen Klick und bei geschlossenem Spiel, nach einer Kopie der Datei.

## Touch Portal

Spielaktionen auf Tasten von [Touch Portal](https://www.touch-portal.com/) (Tablet oder Handy als Tastenfeld), vorerst nur unter Windows. Plugins brauchen **Touch Portal Pro**.

Eingerichtet wird unter *Einstellungen › Tasten & Stream Deck* im Reiter **Touch Portal**. VerseKit und das Overlay müssen laufen.

1. Touch Portal am besten beenden, dann **In Touch Portal einrichten** drücken. VerseKit legt Plugin, Symbolpaket und die Seiten **VerseKit Schiff**, **VerseKit Energie**, **VerseKit Türen & Licht** und **VerseKit** in Touch Portal ab und schaltet die **Schnittstelle für das Plugin** ein (derselbe Schalter wie im Reiter *Stream Deck*). Ist Touch Portal nicht installiert, führt stattdessen ein Knopf zur Webseite. Wurde es noch nie gestartet, einmal starten. Nach dem Einrichten und dem Neustart von Touch Portal erscheint auf deiner Startseite *(main)* die Taste **VerseKit**. Sie führt zur **VerseKit-Startseite** (Seite *VerseKit*), von da kommst du zu allen VerseKit-Seiten und mit **Main** zurück zu *(main)*. Jede andere Seite hat eine Taste **VerseKit** zurück zur Startseite. Alle Aktionen (Spielaktionen, VerseKit-Aktionen wie beim Stream Deck, Emotes) stehen beim Anlegen einer Taste unter **VerseKit** zur Auswahl, so richtest du dir alles ein, wie du magst.
2. Touch Portal neu starten und die Frage, ob es dem Plugin vertrauen soll, bestätigen. Im Reiter steht danach bei **Zustand** „Verbunden: das Plugin fragt.“
3. Ein erneuter Klick (nach einem Update) ersetzt die VerseKit-Dateien und -Seiten, auch eigene Änderungen daran. Andere Seiten bleiben unberührt. Auf deiner Startseite *(main)* legt das Einrichten eine Taste **VerseKit** in das erste freie Feld. Belegte Felder bleiben, wie sie sind, und die Seite von vorher liegt als `(main).tml.versekit-sicherung` daneben. Ist kein Feld frei, sagt es der Reiter, dann legst du die Taste selbst an. Von Hand geht es auch: Schraubenschlüssel › *Plugin importieren...* (`VerseKit.tpp`), *Icon Pack importieren...* (`VerseKit-Icons.tpi`) und die Seiten aus `VerseKit-Seiten-de.tpz2`. Alle Dateien liegen im Programmordner (`%LOCALAPPDATA%\Programs\VerseKit`).
4. Beim Anlegen einer Taste stehen die Aktionen unter **VerseKit**, nach Gruppen sortiert. Unter *On Hold* bleibt die Spieltaste gedrückt, solange du die Taste hältst.
5. Gefährliche Aktionen (Schleudersitz, alle Energie aus) gibt es nur unter *On Hold*. Sie gehen nach 1 Sekunde Halten ans Spiel.

Der Zustand **VerseKit connected** (`yes` / `no`) lässt sich auf eine Taste legen. Ohne laufendes VerseKit tun die Tasten nichts. Fehlt einer Aktion die Taste im Spiel, öffnet VerseKit die Seite „Tasten & Stream Deck“. Nach einem Update des Plugins eine Aktion, die sich geändert hat, neu auf die Taste legen.

### Zustand auf den Tasten

Die Tasten der fertigen Seiten zeigen, was im Spiel gerade ist, über den Reiter **On Event** der Taste: Türen, Türschlösser, Licht und die Energie von Waffen, Schilden und Triebwerken wechseln Titel und Farbe (offen/zu, an/aus). Eigene Tasten baust du genauso: Reiter *On Event*, Block *Wenn VerseKit-Zustand ist/wechselt zu …*, darin *Titel ändern zu* (mit `${value:…}` für den Wert). Für jeden Schalter gibt es ein Ereignis (*Wenn VerseKit … ist*). Die Zustände stehen in der Gruppe **Switches** (Wörter wie `open`/`closed`, `on`/`off`, unabhängig von der Sprache) und in den Gruppen der Telemetrie. Türen und Schlösser sind ein Wert für alle Türen des Schiffs. Einzelne Türen kennt die Telemetrie nicht. Die Telemetrie ist die offizielle des Spiels (ab Star Citizen 5.0). Ist sie aus, zeigen die Tasten „–“.

### VerseKit selbst bedienen

In der Gruppe **VerseKit** stehen die Aktionen der Stream-Deck-Tasten: Overlay, Hauptfenster, Raffinerie lesen, Bauplan scannen, Mein Lager und Staffellager scannen, Handle-Suche, Spielbild, Mining-Scanner, Durchklickbar, Töne, Belegungs-Ordner, Raffinerie-Aufträge, Executive-Hangar, Kontostand, Auftrag, Schiff und **Seite öffnen** (die Seite wählst du in der Liste). Die fertige Seite **VerseKit** hat die wichtigsten. Was die Tasten des Stream Decks anzeigen, gibt es als Zustände (Gruppe *VerseKit*), etwa Overlay an/aus, Raffinerie-Aufträge oder Bereitschaft.

### Live-Werte

Das Plugin liefert Zustände, die du im Text einer Taste anzeigen kannst: Schiffsname, Zahl und Titel des Auftrags mit Ziel und Schritt, dazu alle Telemetriewerte (Kontostand, Schilde, Treibstoff, Quantum, Energie, Warnungen und mehr). Werte mit Anteil gibt es zusätzlich in Prozent. Was gerade nicht geliefert wird, zeigt „–“. Telemetrie braucht eine Spielversion, die sie sendet, und die eingeschaltete Telemetrie in VerseKit.

**Energie:** Das Spiel liefert je System nur *an* oder *aus*, keine Verteilung der Energie auf Waffen, Schilde und Antrieb. Anzeigen lässt sich also der Schaltzustand. Verstellt wird mit den Spielaktionen der Gruppe **Power**.

**Symbole, die sich mitändern:** Für Türen, Türschloss und die Energiesysteme gibt es Bild-Zustände (Gruppe *Pictures*). Auf der Taste die Aktion *Visuals › Change Visuals By Plug-in State* hinzufügen und den Bild-Zustand als Symbol wählen.

### Lager durchsuchen

Die Aktion **Lager: Ware suchen** (Gruppe *My stock*) auf eine Taste legen und den Namen oder einen Teil davon eintragen. Nach dem Drücken stehen Ware, Gesamtmenge und Orte in den drei Zuständen der Gruppe *Stock* und werden aufgefrischt. Das Plugin liest das Lager nur, es ändert nichts.

### Symbolpaket

Das Symbolpaket `VerseKit-Icons.tpi` (mit eingerichtet) enthält zu jeder Spielaktion ein Symbol in der Farbe von VerseKit.

## Handelsrouten

Der Schalter „Nur Raumstationen“ ganz oben beschränkt Start, Ziel, Einzelfahrten,
Ketten und „Überall suchen“ auf Terminals, die laut UEX auf einer Raumstation
liegen, etwa für eine Hull C, die beladen nicht landet. Dazu zählen die
Lagrange-Stationen, die Gateways, die Stationen im Orbit und GrimHEX. Städte
(auch Levski), Außenposten und Bodenbasen zählen nicht. Ob eine Station ein
Frachtdeck für das Schiff hat, prüft der Schalter nicht. Die Einstellung bleibt
gemerkt, auch nach „Zurücksetzen“.

Es ist derselbe Schalter auf der Seite „Verkaufen“: Er gilt dort für die Plätze
zum Verkaufen und Kaufen, die besten Preise und die Verkaufsroute. Eine Ware, die
keine Station nimmt, nennt die Route als unverkauft.

## Kartell-Webseite

Für Mitglieder des Kartells: VerseKit gleicht Mein Hangar mit dem Hangar auf `das-kartell.org` ab, in beide Richtungen. Ab Werk ist das aus.

1. Auf der Webseite anmelden, unter *Mein Hangar* bei *Verse-Kit-Datenabgleich* einen Token erzeugen und kopieren. Er wird nur einmal angezeigt.
2. In VerseKit unter *Einstellungen › Verbindungen › Das Kartell › Kartell-Webseite* den Token einfügen und auf **Mit der Webseite verbinden** drücken. Gib den Token niemandem: Wer ihn hat, kann deinen Hangar dort ändern.
3. Die Vorschau zeigt, was in VerseKit fehlt, was auf der Webseite fehlt, was gleich ist und was VerseKit nicht zuordnen kann. Geändert ist bis hierhin nichts.
4. Schiffe, die nicht abgeglichen werden sollen, mit **Auslassen** herausnehmen. Das gilt besonders für im Spiel gemietete: Die Webseite nennt VerseKit solche Schiffe nicht, sie sehen darum aus, als fehlten sie dort.
5. **Abgleich starten**. Danach gleicht VerseKit beim Start ab, etwa eine Minute nach einer Änderung, alle 30 Minuten und mit **Jetzt abgleichen**. Bevor sich dabei dein Hangar zum ersten Mal ändert, legt VerseKit im Datenordner eine Kopie als `hangar.vor-kartell-<Zeit>.json` ab.

Fehlt ein Schiff später auf einer Seite, steht es unter den Fragen: Du entscheidest, ob es auf der anderen Seite auch entfernt oder behalten wird. Bei **Alle entfernen** nennt VerseKit erst die Anzahl je Seite und fragt noch einmal. Mit einem Schiff in VerseKit gehen auch seine Belegung und seine Kaufdaten. Darum legt VerseKit vor jedem solchen Abgleich im Datenordner eine Kopie als `hangar.vor-entfernen-<Zeit>.json` ab, die letzten fünf bleiben. Hat sich seit der Vorschau etwas geändert, startet kein Abgleich, und du siehst erst die neue Vorschau. Verglichen wird die Anzahl je Schiffstyp. Ist die Erwerbsart auf einer Seite unbekannt, zählt das Schiff trotzdem als dasselbe, und eine bekannte Erwerbsart wird nie durch „unbekannt“ ersetzt. Versicherung, Ausstattung und eigene Namen in Mein Hangar bleiben, wie sie sind. Schiffe, die VerseKit nur aus dem Basetool kennt, und mitgelieferte Fahrzeuge gehen nicht zur Webseite.

Der Token läuft nicht ab. Erzeugst du auf der Webseite einen neuen, gilt der alte sofort nicht mehr. VerseKit sagt es dir dann, und du fügst den neuen ein.

**Trennen** macht den Token auf der Webseite ungültig und löscht ihn in VerseKit, die Schiffe bleiben auf beiden Seiten. Ist die Webseite dabei nicht erreichbar, sagt VerseKit es dir. Trenne die Verbindung dann auch dort unter *Mein Hangar*. Verbindest du dich neu, beginnt es wieder mit der Vorschau. Was genau gesendet wird, steht in der [Datenschutzerklärung](PRIVACY.md#kartell-webseite).

## Einstellungen

In `einstellungen.json` im eigenen Ordner, eine Textdatei, kein Code. Nach dem Ändern VerseKit neu starten. Die Datei wird beim ersten Start angelegt und erklärt jedes Feld selbst.

| Feld | Bedeutung | Standard |
|---|---|---|
| `sprache` | Oberflächensprache: `auto`, `de` oder `en` | `auto` |
| `spiel_ordner` | Wo Star Citizen liegt (leer = automatisch suchen) | leer |
| `pruefintervall_sekunden` | Wie oft die `Game.log` angesehen wird, erlaubt 1 bis 60 | `3` |
| `signalton` | Kurzer Ton bei einem Fund | `true` |

> Position und Größe des Overlays merkt sich VerseKit beim Verschieben und Beenden (`watcher.json` im selben Ordner). Zieh es einfach dorthin, wo du es haben willst. Eine feste Startlage gibt das Programm bewusst **nicht** vor: Wo ein Overlay gut sitzt, hängt am Monitoraufbau. Zum Zurücksetzen die Datei löschen.

> **Eigene Korrekturen:** Stimmt bei einem Bauplan die Angabe zu Klasse, Größe oder Gütegrad nicht, kannst du sie in `bp-overrides.json` im eigenen Ordner überschreiben. Sie hat Vorrang vor allen anderen Quellen. Liegt die Datei woanders, gib den Pfad über die Umgebungsvariable `VERSEKIT_OVERRIDES` an.

**Umgebungsvariablen**, für einen einmaligen Sonderfall, ohne etwas dauerhaft zu ändern:

| Variable | Wirkung |
|---|---|
| `VERSEKIT_HOME` | anderer Ordner für Bestand und Einstellungen |
| `SC_INSTALL_DIR` | anderer Spielordner |
| `VERSEKIT_NO_NET=1` | **keine** Netzabfragen, weder Spieldaten noch Versionsprüfung noch Meldungen |
| `VERSEKIT_SPRACHE` | Sprache für diesen Start (`de` / `en`) |
