# Datenschutz

**Deutsch** · [English](PRIVACY.en.md)

VerseKit läuft auf deinem Rechner. Es gibt kein Konto, keine Werbung und kein
Tracking. Einmal am Tag holt VerseKit bei GitHub eine kleine Datei, mit der sich zählen lässt, wie viele
Installationen es je Version gibt (siehe *Aktive Installationen zählen*). Nur wenn du zugestimmt hast, meldet das Programm einmal am Tag, dass es läuft und welche Seiten
genutzt wurden, ohne Kennung. Gefragt wirst du einmal. Die Antwort lässt sich unter Einstellungen › Allgemein › Datenschutz jederzeit ändern (siehe *Nutzung zählen*). Diese Seite sagt vollständig, was
das Programm liest, was es schreibt, was es aus dem Netz holt und was es verschickt.
Dieselben Angaben, mit Links auf den Quellcode, stehen auf
[versekit.xharig.com/deine-daten](https://versekit.xharig.com/deine-daten/).

## Was auf deinem Rechner gelesen und geschrieben wird

### Spielordner

VerseKit liest die Protokolldateien von Star Citizen (`Game.log` und
`logbackups/`), deine Steuerungsdateien und die Textdatei des Spiels. Daraus
entstehen dein Bauplan-Katalog, dein Auftragsprotokoll und deine Statistik.

In den Protokollen stehen auch dein RSI-Handle und deine RSI-Kontonummer.
VerseKit merkt sich beide in deinen Einstellungen (`eigener_account`,
`eigene_account_kennung`) und je Protokolldatei (`konten-je-log.json`). Es
nutzt sie, um nur die Baupläne deines eigenen Accounts zu zählen und die
Statistik deinem Account zuzuordnen. Der Handle füllt außerdem das Melder-Feld
im Fehlerbericht vor, und mit dem Basetool dient er der Account-Prüfung und
deinem eigenen Eintrag im Lager der Einheit.

VerseKit **schreibt** auch in den Spielordner, aber nur Dateien, die du auch
von Hand bearbeiten könntest: die Textdatei des Spiels (`global.ini`, für
Übersetzung und Bauplan-Angaben), die Steuerung (`actionmaps.xml`), die
Einstellungen (`attributes.xml`), die Grafik-Einstellungen
(`GraphicsSettings.json`) und `user.cfg`. Vorher legt es eine Kopie daneben
(`<Datei>.versekit-<Zeit>`), und solange das Spiel läuft, schreibt es nichts.
Hast du die Bauplan-Angaben eingerichtet, setzt VerseKit sie nach einem Patch
von selbst wieder ein. Den Shader-Zwischenspeicher des Spiels leert es nur auf
deinen Klick. Auf den Speicher des laufenden Spiels greift VerseKit nicht zu.

### Dein Datenordner

Ab Werk der Ordner `VerseKit` in deinen Dokumenten. Den Ort änderst du unter
Einstellungen › Spiel & Daten › Installation & Pfade. Liegen deine Dokumente in OneDrive,
iCloud oder einer anderen Cloud, liegt der Ordner dort mit. Darin liegt alles,
was VerseKit über dich weiß: Bauplan-Bestand, Merkliste, Einstellungen,
Auftragsprotokoll, Statistik, Spielzeit, Lager, Hangar, Beziehungen,
Fehlerprotokoll und die Bilder der Scanner. Spieldaten eines Testkanals (PTU
und andere) bekommen einen eigenen Bereich, dein LIVE-Bestand bleibt unberührt.
Die Sicherungs-ZIP
(*Einstellungen › Spiel & Daten › Sichern & Zurücksetzen*) nimmt all das mit.

Außerhalb des Datenordners legt VerseKit nur ab: einen kleinen Verweis auf den
Ort des Datenordners und Sperrdateien in deinem Benutzerprofil, die
Update-Dateien, die Zugangsdaten des Basetools und der Kartell-Webseite (siehe
[Sicherheit](SECURITY.md)) und, nur wenn du es einschaltest, den
Autostart-Eintrag. Unter Linux auf Knopfdruck einen Eintrag im Startmenü.

### Tastatur

Unter Windows meldet Windows VerseKit jeden Tastendruck (Raw Input). Anders
gehen Tastenkürzel im Spiel nicht, weil Star Citizen gewöhnliche Kürzel
anderer Programme abschaltet. Das läuft, solange das Overlay läuft. VerseKit vergleicht jeden Druck nur mit seinen eigenen Kürzeln (ab
Werk Alt+F12, F9, Alt+F10, Alt+F8 und Alt+F11) und behält im Arbeitsspeicher nur,
welche Tasten gerade gedrückt sind. Was du
tippst, wird weder gespeichert noch verschickt, und nichts wird abgefangen: Das
Spiel bekommt dieselben Tasten. Unter Linux reserviert VerseKit nur seine
eigenen Kürzel und sieht andere Tasten nicht.

### Bildschirm

Unter Windows und unter Linux mit X11 (auch XWayland), und nur, solange Star
Citizen das Fenster im Vordergrund ist. Steht etwas anderes vorn, nimmt VerseKit
kein Bild auf. Liegt ein anderes Fenster über dem Spiel, ist es mit im Bild.
Unter Linux lesen nur der Signatur-Scanner und das Spielbild für das
Signatur-Fenster den Bildschirm, Bildrate und Raffinerie nicht.

| Was | Wann | Was liest es | Was bleibt liegen |
|---|---|---|---|
| Signatur-Scanner | nur eingeschaltet, ab Werk aus | zweimal je Sekunde den Bereich in der Mitte des Spielbilds, nach einem Fund nur um die Zahl | nur der Ausschnitt um die Zahl: angelernte bis 200 (`signatur-bilder`), unsichere bis 12 (`signatur-gemerkt`) |
| Bildrate aus dem Spiel | nur eingeschaltet, ab Werk aus | alle drei Sekunden die rechte obere Ecke | nichts |
| Raffinerie (F9) | auf deinen Tastendruck | einmal das ganze Spielfenster | nur bei einer unsicheren Lesung die Tabelle, sonst das Spielbild verkleinert (höchstens 2560 Pixel breit), die letzten drei (`raffinerie-bilder`), dazu die Zahlenfelder, bis Mein Lager sie übernimmt (`raffinerie-lesung.json`) |
| Spielbild für das Signatur-Fenster (Alt+F10) | auf deinen Tastendruck | einmal das ganze Spielfenster | eine Datei, höchstens 1280 Pixel, das nächste Bild ersetzt sie (`Intern/signatur-spielbild.bin`) |

Auf ganzen Spielbildern können dein Handle und dein aUEC-Stand zu sehen sein.
Alle Bilder liegen im Datenordner und kommen mit in die Sicherungs-ZIP.
Verschickt werden sie nur im Fehlerbericht, nur privat und nur, solange der
Schalter zum privaten Mitsenden an ist (siehe *Fehlerbericht*).

### Spieltelemetrie

Das Spiel bietet auf deinem PC eine lokale Telemetrie an (zum Beispiel
Kontostand, Gesundheit, Tempo). VerseKit liest sie über 127.0.0.1 (oder von dem PC
deines Heimnetzes, dessen Adresse du selbst einträgst), solange
„Spieltelemetrie lesen“ an ist (Einstellungen › Spiel & Daten, ab Werk an).
Nichts davon wird hochgeladen oder an uns oder Dritte gesendet. Die Telemetrie
bleibt auf deinen eigenen Geräten und wird nicht weitergegeben. Licht, Türen,
Landeanfrage und Fahrwerk löst VerseKit im Spiel nur aus, wenn du selbst eine Taste am
Stream Deck oder in Touch Portal drückst, nie von selbst. Was VerseKit
daraus behält (Kontoverlauf, Flugbuch, Sitzungen), steht auf deinem PC in der
Datei `telemetriebuch.json`. Ab Star Citizen 5.0 schaltest du die Telemetrie
im Spiel selbst ein, oder du klickst in VerseKit auf „Telemetrie im Spiel einschalten“:
Dann schreibt es eine Zeile in die `user.cfg`, nur bei geschlossenem Spiel und erst
nach einer Kopie der Datei. Nur für Star Citizen bis 4.x
setzt VerseKit unter Windows die Benutzer-Umgebungsvariable
`GRPC_CLIENT_SERVER_ENABLED` und entfernt sie wieder, wenn du die Telemetrie
ausschaltest. Löschst du `telemetriebuch.json`,
ist das Buch leer. Verlangt das Spiel ein Kennwort, schickt VerseKit es nur an
127.0.0.1 mit. Ein von dir eingefügtes Kennwort liegt im Speicher für Geheimnisse
deines Systems. Sicherungen und Fehlerberichte enthalten es nicht. Trägst du einen
anderen Spiel-PC ein, geht das Kennwort unverschlüsselt durch dein eigenes Netz zu diesem PC.
Adressen aus dem Internet nimmt VerseKit nicht an.

## Was aus dem Netz geholt wird

Nur Abrufe öffentlicher Daten. Von dir geht nur mit, was eine Suche braucht:
bei der Handle-Suche der gesuchte Handle oder Org-Name, bei Preisen die Nummer
der Ware oder des Terminals. Wie bei jedem Abruf sieht die Gegenseite deine
IP-Adresse. Alle Abrufe laufen über https.

| Wofür | Von | Wann |
|---|---|---|
| Neue Versionen und Testversionen | GitHub (api.github.com, github.com) | beim Start und alle zehn Minuten |
| `aktiv.json` der eigenen Version, zum Zählen der Installationen (siehe *Aktive Installationen zählen*) | GitHub (github.com) | einmal am Tag |
| Herkunftsnachweis einer heruntergeladenen Version (siehe [Sicherheit](SECURITY.md)) | api.github.com, das Nachweis-Paket aus GitHubs Speicher bei Microsoft Azure (blob.core.windows.net) | nach jedem Update-Download |
| Herstellungs-, Katalog-, Vertrags- und Bergbaudaten | zuerst der öffentliche Spiegel der scmdb-Daten auf GitHub (raw.githubusercontent.com/KrovaxCode/SCMDB_DATA), sonst scmdb.net | von selbst |
| Preise, Läden, Orte, Gegenstands- und Warenliste | UEX (api.uexcorp.uk) | von selbst und auf den Seiten |
| Serverstatus | status.robertsspaceindustries.com | auf der Seite und für die Kachel der Startseite |
| Schiffswerte | cdn.erkul.games | beim Öffnen von Hangar oder einem Bauplan ohne Daten |
| Daten der Flottenanalyse (Fleetmanifest von Maluh: Spielabläufe, Schiffe, mitgelieferte Fahrzeuge) | GitHub (raw.githubusercontent.com/MaluhTV/SC_Fleetmanifest) | von selbst, höchstens einmal am Tag. Ohne Netz gelten die eingebauten Daten |
| Handle-Suche: Profil, Organisationen und Bilder des Handles oder der Org, die du suchst | robertsspaceindustries.com | nur, wenn du suchst |
| Takt des Executive Hangars (Contested Zones) | contestedzonetimers.com | auf der Seite, höchstens alle sechs Stunden |
| Übersetzungen, die du auswählst | die jeweilige Quelle (etwa StarStrings, Luftwerft, Dymerz) oder die Adresse, die du selbst einträgst | bei der Auswahl, danach von selbst erneuert |
| Geteilte Beziehungsliste („Liste laden“ in der Handle-Suche) | die Adresse, die du selbst einträgst | nur auf deinen Klick |

Jeder Abruf trägt die Kennung `VerseKit/<Version> (+https://versekit.xharig.com)`.
Die Nutzungszählung und der Abruf von `aktiv.json` schicken `VerseKit/<Version>`, der Fehlerbericht `VerseKit`.

Eine geteilte Beziehungsliste lädt VerseKit nur, wenn du auf „Liste laden“
klickst, und nur über https. Dorthin geht nur die übliche Kennung. Die Liste
kommt zu deinen Beziehungen in deinem Datenordner (`beziehungen.json`), deine
eigenen Markierungen bleiben dabei stehen. Die Adresse merkt sich VerseKit in
deinen Einstellungen (`beziehungen_liste_adresse`).

Neue Versionen holt und spielt VerseKit von selbst ein, frühestens zwei Minuten
nach ihrem Erscheinen und nie, solange Star Citizen läuft. Einen Schalter dafür
gibt es nicht.

Mit der Umgebungsvariable `VERSEKIT_NO_NET=1` (jeder Wert außer leer und `0`)
holt und sendet VerseKit gar nichts.

## Aktive Installationen zählen

Damit sich sehen lässt, wie viele Installationen es je Version gibt, holt VerseKit einmal am Tag (nach Weltzeit,
UTC) die kleine Datei `aktiv.json` aus dem Release seiner eigenen Version bei GitHub. GitHub zählt diese Abrufe.

- Das gilt für jede Installation einer veröffentlichten Version, **auch wenn du bei „Nutzung zählen lassen“ mit
  „Nein“ geantwortet** oder noch nicht geantwortet hast.
- Mit geht nur die übliche Kennung `VerseKit/<Version>`. Es gibt keine Anmeldung und keine weiteren Angaben.
- GitHub sieht dabei wie bei jedem Abruf deine IP-Adresse.
- Xharig sieht nur eine Summe je Version und Tag. An einen eigenen Empfänger geht dabei nichts.
- Abstellen lässt es sich mit `VERSEKIT_NO_NET=1`. Dann holt und sendet VerseKit gar nichts aus dem Netz.
- Selbst gebaute Programme, Entwicklungsfassungen (`-dev`) und Testkopien der Daten holen die Datei nicht.
- Klappt der Abruf nicht, versucht VerseKit es frühestens nach einer Stunde wieder. In deinen Einstellungen
  stehen dafür der Tag des letzten Abrufs (`aktiv_gezaehlt`) und die Zeit eines offenen Versuchs
  (`aktiv_versucht`).

## Nutzung zählen

Nur wenn du zugestimmt hast, schickt VerseKit einmal am Tag an `nutzung-versekit.xharig.com` genau diese Angaben:

| Angabe | Beispiel |
|---|---|
| Programmversion | `5.2.10` |
| System | Windows oder Linux |
| Sprache der Oberfläche und des Spiels | `de`, `en` |
| welche Übersetzung du für LIVE gewählt hast, nur die Quelle, nie eine eigene Adresse | `dymerz_de`, `luftwerft_nl`, `eigene`, `ungewaehlt`, `nicht_anfassen` |
| ob du Testversionen angeboten bekommst | ja / nein |
| welche Bereiche eingeschaltet sind | Schiffe, Werkstatt, Handel, Basetool … |
| wie das Overlay läuft | immer sichtbar / nur bei neuen Bauplänen |
| ob VerseKit mit dem Rechner startet | ja / nein |
| der Update-Schalter aus Einstellungen älterer Versionen (in VerseKit 5 ohne Wirkung) | ja / nein |
| welche Kacheln der Startseite du ausgeblendet hast | Spielzeit, Rechner … |
| ob ein Stream-Deck- oder Touch-Portal-Plugin mit VerseKit verbunden war (ja / nein) und welche Fassung das Stream-Deck-Plugin hat, ohne Gerät, Tasten oder Kennung | ja, `5.12.0.1234` |
| welche Seiten im Hauptfenster du geöffnet hast, wie oft | Bauplan-Katalog 12×, Shops 3× |
| auf welchem Weg eine Seite geöffnet wurde | Seitenleiste, Sprung, Overlay, Programmstart, Menüfilter |
| wie viele Klicks es bis zu einer Seite brauchte | Shops: 5× nach 2 Klicks |
| welche Seite du nach wenigen Sekunden wieder verlassen hast, und wo du danach geblieben bist | Verkauf → Shops: 7× |
| wie oft du in Mein Lager von Hand, aus einer Raffinerie-Ausbeute oder mit dem Raffinerie-Scanner eingetragen hast | von Hand eingetragen: 2× |
| wie oft du die Galerie „Was ist neu" geöffnet und daraus eine Seite geöffnet hast | Galerie geöffnet: 1× |
| wie oft du den Menüfilter benutzt hast und wie oft er nichts fand, nie das Suchwort | benutzt: 4×, ohne Treffer: 1× |
| das Alter der Installation in ganzen Tagen, ohne Kennung (ab 60 Tagen immer 60) | 3 Tage |
| wie viele ganze Tage seit deiner letzten Meldung vergangen sind, ohne Datum (ab 92 Tagen immer 92, fehlt bei der allerersten Meldung) | 3 Tage |
| wie oft etwas außerhalb der Seiten geschah: Overlay eingeblendet, Stream-Deck-Taste gedrückt, Bauplan oder Auftrag im Spiel erkannt, Signatur oder Raffinerie-Bildschirm gelesen, Übersetzung installiert, nur die Anzahl | Bauplan erkannt: 4× |
| welche Schritte des Anfangs geschafft sind: Spielordner gefunden, Spiel einmal mitgelesen, erstes Ereignis erkannt | Spielordner, Spiel mitgelesen |
| wie lange das Hauptfenster je Öffnen offen war, nur in Stufen | 5 bis 15 Minuten: 2× |

Das Alter wird nicht zusammen mit Version, System oder Land gezählt. Damit
lässt sich sehen, wie viele neu dazukommen und wie viele nach einer Woche noch
dabei sind, aber nicht, wer. Nur in drei groben Gruppen (neu bis 6 Tage, 7 bis
29 Tage, älter) zählt der Empfänger mit, welche Bereiche von VerseKit genutzt
wurden. So lässt sich sehen, was Leute nutzen, die bleiben. Gruppen mit weniger
als 5 Meldungen zeigt die Übersicht nicht.

Aus der Pause lässt sich zählen, wie viele verschiedene Leute VerseKit in einer
Woche oder einem Monat nutzen, ohne dass dafür eine Kennung nötig ist. Die
Anfangsschritte zeigen, wo neue Nutzer hängen bleiben. Auch hier geht kein Name,
kein Inhalt und kein Zeitpunkt hinaus, nur Zahlen und feste Bezeichnungen.
Welche Anfangsschritte geschafft sind, merkt sich VerseKit in deinen
Einstellungen (`nutzung_einrichtung`). Gesendet wird nur die Zahl der
Tage, nie das Datum. Das Datum der Installation merkt sich VerseKit einmal als
Tag ohne Uhrzeit in deinen Einstellungen (`installiert_am`). Bei einer
Installation, die es schon gab, ist es der älteste Tag, den dein Datenordner
belegt, sonst der Tag des ersten Starts.

Die Seiten- und Handlungsangaben sind nur Zähler seit der letzten Meldung, mit
festen Kennungen: keine Inhalte, keine Mengen, keine Rohstoffe, keine
Suchbegriffe, keine Namen, keine Uhrzeiten. Sie liegen bis zur nächsten Meldung in deinem Datenordner
(`seitennutzung.json`) und werden danach geleert. Wo die Meldung nicht
gesendet wird (siehe unten), wird auch nicht mitgezählt.

Gesendet wird beim Start. Danach sieht VerseKit jede Stunde nach, ob die
Meldung des Tages schon angekommen ist. Den Tag merkt es sich erst, wenn der
Empfänger sie angenommen hat (`nutzung_zuletzt`). Weil die Meldung schon beim
Start hinausgeht, merkt sich VerseKit in deinen Einstellungen, ob ein Plugin
für Stream Deck oder Touch Portal verbunden war und welche Fassung das
Stream-Deck-Plugin hatte (`nutzung_plugins`), und meldet den Stand des
früheren Laufs.

Dazu das **Land**, das Cloudflare bei jeder Anfrage selbst erkennt, nur das
Länderkürzel, keine Stadt, keine Region. Keine Kennung, kein Name, kein
RSI-Handle, keine Pfade. Gespeichert werden dort nur Zähler je Tag: Version,
System und Land zusammen, jede weitere Angabe für sich, das Alter getrennt von
allem anderen außer den genutzten Bereichen in drei groben Gruppen (siehe oben). Angaben, die nicht auf der Liste stehen, lehnt der Empfänger ab.
Deine IP-Adresse dient nur kurz der Mengenbremse und wird nicht abgelegt.
Damit lässt sich zählen, wie viele
VerseKit an einem Tag nutzen und was davon, aber nicht, wer, und auch keine
einzelne Installation über mehrere Tage verfolgen. Die Zahlen sieht nur der
Entwickler.

Die Meldung ist ab Werk aus. Beim ersten Start, bei einer Installation, die
sie vor VerseKit 5.11 an hatte, einmal nach dem Update, fragt VerseKit in einem
Fenster mit den gleich großen Knöpfen „Ja, zählen“ und „Nein“. Wer sie schon
vorher ausgeschaltet hatte, wird nicht gefragt und bleibt aus. Bis du
antwortest, geht keine Meldung hinaus und nichts wird mitgezählt. Die Antwort merkt sich
VerseKit (`nutzung_melden` und `nutzung_gefragt` in deinen Einstellungen) und
fragt nie wieder. Unter Einstellungen › Allgemein › Datenschutz änderst du sie
jederzeit mit dem Schalter „Nutzung zählen lassen“. Schaltest du ihn aus, geht
keine Meldung mehr hinaus und nichts wird mehr mitgezählt, und die bisherigen Zähler löscht
VerseKit beim nächsten Zählversuch. Ebenso entfällt sie mit `VERSEKIT_NO_NET=1`.

Im selben Abschnitt der Einstellungen steht der Schalter „Hinweis auf einen
Stern bei GitHub“. Der Hinweis erscheint ein einziges Mal und sendet nichts.

## Downloads über die Webseite

Die Download-Knöpfe auf versekit.xharig.com führen über `xharig.com/windows`
und `xharig.com/linux` zur Datei bei GitHub. Auf diesem Weg wird gezählt: Tag,
System und das **Land**, das Cloudflare selbst erkennt. Trägt der Link ein
Kanal-Kennzeichen (etwa `xharig.com/windows?ref=discord`, damit sich zeigt,
welcher Beitrag Downloads gebracht hat), wird auch das je Tag gezählt, für sich
und nicht zusammen mit System oder Land. Keine IP-Adresse, keine Stadt, keine
Kennung, kein Cookie. Wer direkt bei GitHub lädt, wird hier nicht gezählt.

Dasselbe Kennzeichen gilt für die Webseite selbst: Rufst du sie mit einem
Kennzeichen auf (etwa `versekit.xharig.com/?ref=discord`), meldet die Seite das
einmal an `nutzung-versekit.xharig.com`, und gezählt wird nur das Kennzeichen je
Tag. Auch hier wird nichts über dich gespeichert: keine IP-Adresse (sie dient
nur kurz der Mengenbremse und wird nicht abgelegt), kein Land, keine Kennung,
kein Cookie. Ohne Kennzeichen am Link sendet die Seite nichts.

## Fehlerbericht

Eine Meldung geht **nur hinaus, wenn du auf *Öffentlich melden* oder *Nur
privat senden* klickst**. Der Klick ist deine Zustimmung. Vorher zeigt die Seite,
was öffentlich wird und was privat bleibt. Von selbst geht keine Meldung hinaus. Nach einem Absturz sagt VerseKit das beim
nächsten Start einmal und öffnet auf deinen Wunsch die Seite *Fehler melden*.
Friert das Fenster 10 Sekunden ein, schreibt VerseKit einen Bericht nur in das
Fehlerprotokoll auf deinem PC.

**Öffentlich** auf [GitHub](https://github.com/Xharig/VerseKit/issues) steht
nur, was die Seite unter *Das wird öffentlich* zeigt, und nur, wenn du dem
zustimmst: Titel, Bereich, Art, deine Beschreibung, Version und System, bei
einem Fehler wie oft er auftritt, bei einem Absturz die Fehlermeldung mit
Stelle und die Nummer der Meldung. Dein Name steht dort nur, wenn du *Name auch
öffentlich zeigen* einschaltest. VerseKit merkt sich diesen Schalter: Er bleibt
an, bis du ihn ausschaltest. Jeder kann diesen Text lesen, Suchmaschinen
ebenfalls.

**Privat** beim Entwickler bleiben dein Name und, solange der Schalter
*Technischen Bericht, Bilder und Scan-Bilder privat mitsenden* an ist (er ist es
ab Werk), der technische Bericht, die Bilder und die Scan-Bilder. Ist er aus,
gehen nur dein Text, deine Angaben in den Feldern, die Version und das System
hinaus. Alles Private liegt in einem privaten Verzeichnis auf GitHub. Du kannst auch nur
privat senden, dann entsteht nichts Öffentliches. Ältere Fassungen von
VerseKit (5.14.0 und älter) schicken ihren Bericht wie bisher nur in den
privaten Meldekanal des Projekts auf Discord, nie nach GitHub.

Alles läuft über `bericht.xharig.com`, einen Empfänger bei Cloudflare. Er
prüft die Eingaben, ersetzt Zugangsdaten ein zweites Mal und gibt sie an
GitHub weiter. Er merkt sich zu jeder Meldungsnummer, welche Schritte erledigt
sind, die Namen der Dateien, die er selbst ohne deinen Namen vergibt, und eine
Prüfsumme des Schlüssels der Meldung. Berichtstexte, Namen und IP-Adressen
speichert er nicht. Die IP-Adresse dient nur dazu, zu viele
Sendungen und Abfragen abzuweisen, in kurzer Zeit, je Stunde und je Tag
(höchstens 10 neue Meldungen und 20 Antworten je Absender). Für diese Grenzen
bildet er aus der Adresse (bei IPv6 aus dem Netzteil) und einem Zufallswert, der
jeden Tag neu ist, eine Prüfsumme. Auch das Nachsehen nach Antworten zählt er
unter derselben Prüfsumme. Bei IPv6 bildet er eine zweite aus dem größeren Netz
deines Anschlusses, für das eine höhere Grenze gilt (30 neue Meldungen und 40
Antworten je Tag). Zufallswert, Prüfsummen und die Zähler dazu speichert er
höchstens bis zum Ende des Tages (Weltzeit) und löscht sie dann. Die Adresse selbst wird nie
gespeichert oder protokolliert. Stand und Antworten,
die er für dich bei GitHub holt, hält er höchstens eine Minute im
Arbeitsspeicher.

Vor dem Senden ersetzt VerseKit in allem, was du schreibst oder mitsendest
(Titel, Beschreibung, System, Fehlermeldung und Stelle, Antworten und
technischer Bericht): deinen Benutzernamen, deinen Heimat- und Dokumente-Ordner
in jedem Pfad, den Rechnernamen, IP- und Netzwerkkarten-Adressen, Mailadressen, Handles und
Spielernummern aus den Protokollen, den Namen aus dem Namensfeld und alles, was
nach Zugangsdaten aussieht. Nur das Namensfeld selbst bleibt, wie du es
schreibst. Ein Schlüssel, eine Mailadresse oder eine IP-Adresse darin wird
trotzdem ersetzt. Schaltest du den Namen öffentlich, steht er als deine Angabe
dabei. Ein Name, der wie „Xharig“ aussieht, steht nie öffentlich. Pfade außerhalb deines Heimatordners (etwa ein Spielordner auf `D:\`)
bleiben stehen. Die Vorschau zeigt den Text so, wie er hinausgeht. Die Stelle
eines Absturzes nennt Datei und Zeile im Programm.

Ist dein Name noch leer, ist das Feld mit deinem Spiel-Account vorausgefüllt,
sofern auf der Seite *Erkennung* einer gewählt ist. Du kannst ihn ändern oder
leeren. Leer geht kein Name mit. Die ZIP mit den Scan-Bildern heißt immer
`scan-bilder.zip`. Der Ordner darin trägt den Namen aus dem Feld.

**Meine Meldungen:** Zu jeder Meldung legt VerseKit in seinem Datenordner
(`meldungen.json`) einen zufälligen Schlüssel ab. Nur damit lassen sich Stand
und Antworten abrufen und Antworten schreiben. Der Schlüssel steht in keiner
Sicherung. Wer die Datei löscht, sieht die Unterhaltungen in VerseKit nicht
mehr. Liegen Meldungen vor, fragt VerseKit höchstens alle sechs Stunden nach
neuen Antworten zu den offenen Meldungen und reihum zu den erledigten. Dein
eigener Text steht in der Datei so, wie er hinausging. Schickst du als Antwort
nur ein Bild, steht im Gespräch auf GitHub der Satz „Bild privat mitgeschickt.“ Angezeigt werden die Antworten des Entwicklers und deine
eigenen. Bei einer nur privaten Meldung sind das allein die Antworten, die er
ausdrücklich an dich richtet. Seine internen Notizen erreichen dich nicht. Antworten auf eine öffentliche Meldung sind öffentlich, Bilder dazu
bleiben privat.

**Wie lange:** Öffentliche Einträge und private Berichte bleiben bei GitHub,
bis sie gelöscht werden. Auch eine gelöschte Datei bleibt dort im
Änderungsverlauf des privaten Verzeichnisses erhalten. Möchtest du etwas
entfernt haben, schreib an den Entwickler und nenne die Nummer deiner Meldung.

Klappt das Senden nicht, kannst du den Bericht als ZIP speichern. Dabei wird
nichts gesendet. Die ZIP enthält private Angaben. Ist der Schalter zum privaten
Mitsenden aus, fehlen darin der technische Bericht und die Bilder.

Bilder, die du selbst anhängst (bis zu vier), und die Scan-Bilder gehen nur
privat und nur bei eingeschaltetem Schalter mit. Bilder, die du unter *Meine
Meldungen* selbst an eine Antwort anhängst, gehen privat mit, auch wenn der
Schalter aus ist. Die Metadaten deiner Bilder
werden vorher entfernt. Von den Scan-Bildern gehen die neuesten zuerst, so viele,
wie Platz haben. Scan-Bilder sind bei Signaturen die
angelernten Ausschnitte um die Zahl (bis zu 200) und deine eigenen
Ziffern-Dateien, beim Raffinerie-Scanner die Tabelle des Terminals aus einer
Lesung, die nicht sicher war (die letzten drei). Nur wenn die Tabelle gar nicht
gefunden wurde, ist es das Spielbild, verkleinert. Darauf können dein Handle
und dein aUEC-Stand zu sehen sein. Das Spielbild für das Signatur-Fenster und
die unsicheren Signatur-Ausschnitte (`signatur-gemerkt`) gehen nie mit.

## Orga verbinden

Nur wenn du unter Einstellungen › Orga verbinden die Adresse einer Orga
einträgst und im Panel der Orga den Code bestätigst, spricht VerseKit mit
deren Server (offener Orga-Standard, nur über https). Die Zugangsdaten liegen
nur in deinem Benutzerordner, nie im Datenordner, in der Sicherung oder im
Fehlerbericht. Welche Rechte VerseKit bekommt, legst du im Panel fest. Ob eine
Orga-Seite sichtbar ist, entscheidet zusätzlich ein Schalter je Orga und Bereich
(ab Werk aus).

- **Was zurückkommt:** Bestand, Baupläne und Aufträge der Orga, mit den Namen
  der Mitglieder, die sie geteilt haben. VerseKit holt sie, wenn du die Seite
  öffnest und die Daten älter als zehn Minuten sind, und auf den Knopf
  „Aktualisieren“, nie im Takt. Sie bleiben nur im Arbeitsspeicher: nie in
  einer Datei, nie in der Sicherung, nie im Fehlerbericht. Dein eigenes Lager
  und dein eigener Bauplan-Katalog ändern sie nie. Im Streamer-Modus erscheinen
  die Namen der Mitglieder und die Adresse der Orga nicht.
- **Was hinausgeht:** nur auf deinen Klick. „Bestand teilen“ schickt die Liste,
  die die Bestätigungskarte vorher zeigt: Name, Menge, Einheit, Qualität und
  Ort jeder Zeile, nie Kaufpreise, nie gestohlene Ware, nie Zeilen, deren
  englischen Namen VerseKit nicht sicher kennt. „Meine Baupläne teilen“
  schickt die Namen deiner Baupläne ohne die Startbaupläne. „Lieferung buchen“
  schickt die Mengen, die du eingibst. Die Orga ersetzt beim Teilen, was sie
  bisher von dir hat. „Teilen beenden“ löscht es dort. VerseKit merkt sich nur
  Zeit und Zahl des letzten Teilens (`teilen.json` im Ordner der
  Orga-Verbindungen), keine Namen und keine Mengen.
- **`VERSEKIT_NO_NET=1`** sperrt auch alle Anfragen an eine Orga. Nur Adressen
  auf deinem eigenen Rechner (`localhost`, `127.0.0.1`), etwa ein Testserver,
  bleiben erreichbar.

## KRT Profit Basetool

Nur, wenn du VerseKit ausdrücklich verbindest **und** den Abgleich
einschaltest. Ab Werk ist beides aus.

**Was hingeht**, je nach Bereich, den du einschaltest: deine Baupläne (Name,
Kennung des Basetools, Zeitpunkt und woher VerseKit sie kennt), deine
Lagerposten aus Mein Lager (Rohstoffe, Verkaufsware und Items, jeweils Material, Ort, Qualität, Menge,
„gestohlen". Gibst du einen Posten ins Lager der Einheit oder nimmst ihn
zurück, dazu die gewählte Einheit und die Menge) und deine Schiffe (Typ, Versicherung, eigener Name,
„Einsatzbereit" und die Einheit, in der ein Schiff steht). Dazu der Name, den du
dieser Installation gibst, nie der Name deines Rechners, und, nur für die
Account-Prüfung, dein RSI-Handle. Nie Kaufdaten (Preis, Kaufdatum, Paket).
Daten anderer Mitglieder nur, wenn du als Logistiker im **Lager der Einheit**
buchst: dann die Buchung selbst, also welcher Eintrag, Menge, Ort, Notiz,
Reservierung, Verkaufserlös und der Besitzer als Pseudonym, das das Basetool
nur für VerseKit vergibt. Vor dem Einbuchen schlägt VerseKit die Ware beim
Basetool nach: Dafür geht der Warenname bzw. die UEX-Nummer der Ware hin, auch
wenn danach nichts gebucht wird.
Mit dem Bereich **Raffinerieaufträge abgleichen** gehen deine in VerseKit erfassten
Raffinerie-Aufträge hin: die Raffinerie, die Endzeit, je Gut der Rohstoff,
die Ausbeute in cSCU und die Qualität, dazu die gewählte Einheit und ein
zufälliger Schlüssel, den VerseKit dem Auftrag gibt. Die eingesetzte Menge
zeigt das Spiel nicht, sie geht als „unbekannt" hin. Ändert sich die Endzeit,
geht die neue hin. Buchst du die Ausbeute in Mein Lager, nur die Meldung
„abgeholt", ohne Mengen (das Lager selbst geht über den Lager-Abgleich). Zum
Zuordnen schlägt VerseKit die Namen der Rohstoffe beim Basetool nach.

**Was zurückkommt:** deine eigenen Baupläne, Lagerposten und Schiffe aus dem
Basetool, je Lagerposten, wie viel davon persönlich ist und wie viel im
Lager welcher Einheit liegt, bei Hangar und Lager dazu die Liste der
Einheiten, in denen du Mitglied bist (nur im Speicher, für die Auswahl auf
der Schiffskarte und beim Teilen). Mit dem Bereich
*Lager der Einheit* das gemeinsame Lager deiner Einheiten (als Logistiker samt
Besitzern und Notizen), mit dem Bedarf als Logistiker die Aufträge deiner
Einheit mit Auftraggeber und Kommentar. Beides nur im Speicher, höchstens
7 Tage, nie in einer Datei oder Sicherung. Mit den Raffinerie-Aufträgen deine
offenen Raffinerie-Aufträge, auch die, die du im Basetool angelegt hast, mit
allem, was das Basetool dazu liefert (Ort, Methode, Zeiten, Status, Güter
und, falls dort eingetragen, Kosten und Erlös). Im Basetool angelegte
Aufträge übernimmt VerseKit, damit das Overlay sie meldet. Mit den
Ausstattungen alle deine Ausstattungen aus dem Basetool, auch die, die du dort
angelegt hast: Name, Schiff, je Platz Bauteil, Bauweg, Bauplan und Qualität, die
Lackierung, Kennungen und Versionsnummern. Die Liste bleibt nur im Speicher. Was
du daraus übernimmst, steht danach in deinem Hangar.

**Leihschiffe und Aufträge:** Mit dem Schalter *Aufträge lesen* (ab Werk an,
braucht eine zusätzliche Erlaubnis im Basetool) liest VerseKit auf der Seite
*Aufträge (Basetool)* deine Aufträge aus dem Basetool. Sie bleiben nur im
Speicher, nie in einer Datei, einer Sicherung, einem Protokoll oder der
Diagnose. Die Leihschiffe, die dir das Basetool gibt, kommen mit dem
Hangar-Abgleich und stehen in der Stand-Datei. Der Schalter *Leihschiffe
anzeigen* (ab Werk an) zeigt sie in Mein Hangar. Beides wird nur gelesen,
nichts geschrieben.

**Ausstattungen:** Nur mit dem eigenen Schalter *Ausstattungen abgleichen*
(ab Werk aus) und den zusätzlichen Erlaubnissen im Basetool. Sobald beides da
ist, liest VerseKit bei jedem Abgleich alle deine Ausstattungen aus dem
Basetool, schon für die Vorschau. Gesendet und in deinen Hangar geschrieben wird
erst nach deinem Ja. Abgeglichen werden die Ausstattungen der Schiffe, die mit
dem Basetool verknüpft sind, in beide Richtungen.

Hin gehen: ihr Name, je Platz das Bauteil, ob gekauft oder gebaut, bei gebauten
Teilen der Bauplan und die Qualität je Rezeptplatz, die Lackierung und eine
Kennung, die VerseKit der Ausstattung gibt. Dazu die Kennungen, die das
Basetool selbst für die Ausstattung und das Schiff vergeben hat, und seine
Versionsnummern der Ausstattung, auch beim Löschen, das nur nach deinem Ja
passiert. Überschreibt eine Sendung etwas, das im Basetool entfernt wurde, sagt
sie das dazu. Jede Sendung trägt außerdem eine zufällige Nummer, an der das
Basetool eine Wiederholung erkennt. Welche Ausstattung im Spiel eingebaut ist, geht nie hin und kommt nie
her. Batterien, Avionik, Schwerkraftgeneratoren und Container bleiben auf deinem
Rechner.

Die Liste aus dem Basetool wird nicht gespeichert. In der Stand-Datei stehen:
dein Ja oder die offene Vorschau, offene Fragen und deine Antworten, die Namen
der Ausstattungen und ihrer Schiffe, die Plätze, die nur auf deinem Rechner
bleiben, Hinweise, warum eine Ausstattung nicht gesendet wird, je Ausstattung
die Kennungen und Prüfsummen ihrer Plätze vom letzten Abgleich und von dem, was
gerade unterwegs ist, welche du nur auf einer Seite behältst und die Kennungen
gelöschter Ausstattungen. Zu jedem Platz, der im Basetool eine Qualität hat, merkt
sich VerseKit dort eine Prüfsumme, die Nummer des Spielstands und die Namen der
Zutaten, die Werte nur, solange die Vorschau oder eine Frage dazu offen ist. Zu einer abgelehnten Änderung stehen dort ihre
Prüfsumme, die zufällige Nummer der Sendung, das Ergebnis, der Grund und die
Zeit, zu einer angehaltenen nur Prüfsummen und eine Ablaufzeit, zu einer
Sendung ohne Antwort ihre Nummer. In
`basetool_katalog.json` stehen die Listen des Basetools, welche Teile und Plätze
es kennt, und die Nummer ihres Spielstands (ohne Angaben über dich).

In deinem Hangar (`hangar.json`), und damit in der Sicherungs-ZIP, steht bei jeder
abgeglichenen Ausstattung VerseKits eigener Schlüssel (`abgleichId`, im Basetool heißt er
`externalId`). Bei einer Ausstattung, die du im Basetool angelegt hast, entsteht er
als Prüfsumme aus deren Kennung dort. Die Kennung des Basetools selbst steht nur
in der Stand-Datei. Vor dem Schreiben in den Hangar legt VerseKit eine Kopie an
(`hangar.bak.json`), die durch die nächste ersetzt wird.

Beim **Trennen** löscht VerseKit die Stand-Datei und ihre vorige Fassung. Hat
VerseKit das Basetool seit dem Programmstart noch nicht erreicht und erreicht es
auch dann nicht, bleiben beide liegen. Auf deinem Rechner bleiben: alle
Ausstattungen im Hangar, auch die aus dem Basetool übernommenen, mit ihrem
Schlüssel, die letzte Kopie des Hangars, deine eigenen Sicherungen und die
Katalogliste `basetool_katalog.json`. Wie lange die
Ausstattungen im Basetool bleiben, regelt dessen Datenschutzerklärung.

**Handelsrouten:** Nur mit verbundenem Basetool und dem Schalter *Handelsrouten*
(ab Werk an). Das Anmelden fragt die Erlaubnisse dafür nie an. Du erteilst sie
erst mit dem Knopf *Erlaubnis erteilen*, sobald das Basetool sie anbietet. Dann zeigt der Reiter *Fahrten* unter *Handel* auch die Handelsrouten
des Basetools. Öffnest du ihn, liest VerseKit die Auswahllisten (Systeme, Terminals,
Waren, Schiffstypen, Antriebe) und deine dort eingestellten Zeiten je Stopp.
Hin geht nur, was du selbst auslöst: eine Suche mit deinen Angaben
(Schiffstypen, Antrieb, Start, Ziel, Startgeld, freier Platz und Filter), der
Code einer geteilten Route, Name und Notiz einer Route, die du speicherst oder
umbenennst, das Ersetzen und Löschen, beim Flug jeder Schritt, jeder Haken mit
Menge und Preis und jede Markierung „ausverkauft“, und eine Ortsmeldung
(Terminal, Ware, Wert), die du abschickst. VerseKit rechnet und meldet nie von
selbst. Zurück kommen die Routen mit ihren Preisen und Zeiten, deine
gespeicherten Routen, dein laufender Flug mit Ladung und Geld, deine beendeten
Flüge, deine eigenen Meldungen und die Mittelwerte aller Mitglieder, ohne
Namen. **Alles davon bleibt nur im Speicher**, nie in einer Datei, einer
Sicherung oder einem Fehlerbericht. Im Fehlerprotokoll steht höchstens der
Fehlercode, nie ein Routenname oder ein Code zum Teilen. In deinen
Einstellungen stehen nur der Schalter, welche dieser Erlaubnisse das Basetool
für VerseKit abgelehnt hat, und Kennungen: die eines Speicherns, auf das noch
keine Antwort kam, und die eines Flugstarts, aus dem noch kein Flug wurde. So
geschieht nach einem Neustart nichts doppelt. Statt des Routennamens steht dabei
nur eine Prüfsumme. Beim Trennen verschwinden die Kennungen.

**Kartellbank:** Nur mit dem eigenen Schalter *Kartellbank anzeigen*. VerseKit liest
die Konten, die du im Basetool sehen darfst (Name, Nummer, Art, Einheit,
Stand, Zielstand, Veränderung und Verlauf der letzten 30 Tage, ob und bis zu
welcher Grenze du dort Anträge stellen darfst), und deine eigenen Anträge mit
Status, Prüfer und Ablehnungsgrund. Öffnest du ein Konto, kommen dessen
letzte 100 Buchungen (mit Gegenkonto und, falls erfasst und nicht verborgen,
dem Namen des Gegenübers) und der Kontostand der letzten 90 Tage dazu. Nur mit
dem zweiten Schalter *Warteschlange als Bankmitarbeiter* und nur, wenn du im Basetool
Bankmitarbeiter bist, kommt die Warteschlange: offene und freizugebende
Anträge anderer Mitglieder mit Betrag, Konten, Begründung, Notiz und dem
Namen des Antragstellers, sofern er ihn nicht verbirgt. Hin geht nur, was du
auf der Seite Kartellbank selbst abschickst: ein neuer Antrag (Art, Konto,
Zielkonto, Betrag, Notiz, Begründung), eine Korrektur deines offenen Antrags
(Betrag, Notiz, Begründung, Zielkonto) oder das Zurückziehen. Bestätigen,
Ablehnen und Freigeben gehen nie über VerseKit, nur im Basetool. **Alles aus
der Kartellbank bleibt nur im Speicher**, höchstens 7 Tage, nie in einer
Datei, einer Sicherung oder einem Fehlerbericht. Im Fehlerprotokoll steht
höchstens der Fehlercode, ohne Konto oder Antrag. Das Overlay bekommt die
Kontostände und die Zahl offener Anträge direkt vom Hauptfenster, ohne Datei.
Gespeichert werden nur die beiden Schalter in deinen Einstellungen.

**Was gespeichert wird:** der abgeglichene Stand in deinem Datenordner
(`basetool-<Kennung>.json`, daneben die Vorgängerfassung
`basetool-<Kennung>.bak.json`), die Zugangsdaten nur im Schlüsselspeicher
deines Systems (siehe [Sicherheit](SECURITY.md)). Daten aus dem Basetool
bleiben auf deinem Rechner und gehen an niemanden weiter.

In dieser Stand-Datei stehen **dein RSI-Handle** (aus der Account-Prüfung) und
die **Liste deiner abgeglichenen Baupläne**, Lagerposten und Schiffe, mit den
Raffinerie-Aufträgen dazu deine offenen Raffinerie-Aufträge, wie das Basetool
sie liefert. In deinen Raffinerie-Aufträgen (`raffinerie-auftraege.json`)
merkt sich VerseKit je Auftrag den Schlüssel bzw. die Kennung des
Basetool-Auftrags. Übernommene Aufträge stehen dort mit Material, Ausbeute,
Ort und Endzeit wie deine eigenen. Die Stand-Datei liegt
im Datenordner und kommt deshalb mit in die **Sicherungs-ZIP**
(*Einstellungen → Spiel & Daten → Sichern & Zurücksetzen*). Liegt dein Datenordner in einer
Cloud (OneDrive, iCloud …) oder auf einer geteilten Platte, liegt sie dort mit.
Die Zugangsdaten selbst sind nie im Datenordner und nie in der Sicherung.

**Trennen** widerruft die Verbindung beim Basetool und löscht die Zugangsdaten
(Erneuerungs-Token und Schlüssel dieser Installation) und den abgeglichenen
Stand: `basetool-<Kennung>.json` **und** `basetool-<Kennung>.bak.json`, und
leert die Kartellbank im Speicher. Deine Raffinerie-Aufträge bleiben mit
ihren Schlüsseln, bis sie wie jeder Auftrag aus der Liste fallen. Was
schon in einer Sicherungs-ZIP steckt, bleibt dort, bis du sie löschst.

**Fehlerbericht:** Er kann die Namen von Bauplänen enthalten, die VerseKit
nicht zuordnen kann, darunter auch solche, die aus dem Basetool kamen. Die
Zugangsdaten stehen nie darin, dein RSI-Handle nur oben als Melder, solange du
das Feld nicht änderst oder leerst (siehe [Fehlerbericht](#fehlerbericht)), und er geht nur hinaus,
wenn du ihn selbst abschickst. Was das Basetool selbst mit deinen Daten tut,
regelt seine eigene Datenschutzerklärung auf
[profit-base.online](https://profit-base.online).

## Kartell-Webseite

Nur, wenn du VerseKit unter *Einstellungen → Verbindungen → Das Kartell →
Kartell-Webseite* ausdrücklich mit deinem Konto auf `das-kartell.org` verbindest. Ab Werk ist es
aus. Vorabversionen (mit `-rc` in der Versionsnummer) sprechen statt dessen mit
dem Testsystem `das-kartell.support`.

**Was hingeht:** mit jeder Anfrage der Token, den du auf der Webseite erzeugt
und in VerseKit eingefügt hast, und die Version von VerseKit. Damit fragt
VerseKit deinen Hangar dort zuerst nur ab. Erst wenn du den Abgleich startest, gehen
Änderungen hin: je Schiffstyp die Kennung des Typs auf der Webseite, die
Erwerbsart (Pledge, im Spiel gekauft oder unbekannt), die Anzahl und die
Versionsnummer des Eintrags dort, dazu ein zufälliger Schlüssel je Sendung.
Hat ein Eintrag auf der Webseite eigene Schiffsnamen und werden es weniger
Schiffe, gehen die übrigen dieser Namen wieder mit hin.

**Was nie hingeht:** Preis, Kaufdatum, Paket, Pledge-Nummer, Versicherung,
Ausstattung, deine eigenen Schiffsnamen aus VerseKit, Telemetrie, dein
RSI-Handle und der Name deines Rechners. Schiffe, die VerseKit nur aus dem
Basetool kennt, mitgelieferte Fahrzeuge und Schiffe, die du auslässt, gehen
auch nicht hin.

**Was zurückkommt:** dein Name auf der Webseite, die Liste der Schiffstypen und
dein Hangar dort. Mit gestartetem Abgleich trägt VerseKit fehlende Schiffe mit
Name, Hersteller und Erwerbsart in deinen Hangar (`hangar.json`) ein. Hast du
auch den Hangar-Abgleich des Basetools eingeschaltet, können diese Schiffe von
dort aus auch ins Basetool gehen.

**Entfernt wird nichts von selbst.** Fehlt ein Schiff auf einer Seite, fragt
VerseKit, bevor es auf der anderen entfernt wird.

**Wann:** beim Start, etwa eine Minute nach einer Änderung an deinem Hangar,
alle 30 Minuten und auf Knopfdruck.

**Was gespeichert wird:** in `kartell-abgleich.json` im Datenordner dein Name
auf der Webseite, seit wann du verbunden bist, der letzte Abgleich, die
abgeglichene Anzahl je Schiffstyp, die ausgelassenen Typen, eine
Sendung, deren Antwort noch fehlt, und die Liste der Schiffstypen. Beim
Testsystem heißt die Datei `kartell-abgleich-test.json`. Vor der ersten Änderung an deinem Hangar kommt eine Kopie von ihm
als `hangar.vor-kartell-<Zeit>.json` dazu, vor jedem Abgleich, der dort
Schiffe entfernt, eine als `hangar.vor-entfernen-<Zeit>.json` (die letzten fünf
bleiben). Die Datei mit dem Stand kommt mit in
die Sicherungs-ZIP. Der Token
liegt nur im Schlüsselspeicher deines Systems (siehe
[Sicherheit](SECURITY.md)), nie im Datenordner, in einer Sicherung, im
Fehlerprotokoll oder in einem Fehlerbericht.

**Trennen** macht den Token auf der Webseite ungültig und löscht ihn und den
abgeglichenen Stand auf deinem Rechner. Bestätigt die Webseite das nicht, sagt
VerseKit es dir. Dann trennst du die Verbindung dort unter *Mein Hangar*.
Nur die Liste der Schiffstypen bleibt. Deine
Schiffe bleiben auf beiden Seiten, wie sie sind. Was die Webseite selbst mit
deinen Daten tut, regelt ihre eigene Datenschutzerklärung.

## Hangar-Exporter

Damit der **Hangar-Exporter** (eine Browser-Erweiterung von Drachennarr) deinen
Hangar direkt an VerseKit schicken kann, nimmt VerseKit Lieferungen auf einem
kleinen Anschluss **nur auf deinem eigenen Rechner** an (`127.0.0.1`, den Port
nennt die Hangar-Seite neben dem Kopplungscode). Das gibt es nur mit eigenen
Daten, nicht in der Vorschau. Ab Werk ist es an. Unter *Mein Hangar → Kopplung
verwalten* schaltest du es aus. Dann bleibt der Anschluss offen, lehnt aber
jede Lieferung ab. VerseKit selbst schickt dabei nichts ins Netz.

**Wer liefern darf:** nur, wer den **Kopplungscode** kennt. Du fügst ihn einmal
in die Erweiterung ein. Er bleibt gleich, bis du ihn erneuerst. Danach gilt der
alte nicht mehr. Der Code liegt in deiner Einstellungsdatei im Datenordner und
steht nie in einer Meldung, einem Protokoll oder einer Antwort von VerseKit,
im Fehlerbericht nur als Punkte. Mit der Einstellungsdatei kommt er in die
Sicherungs-ZIP. Beim Zurückspielen einer Sicherung übernimmt VerseKit ihn
nicht, es gilt der Code, den diese Installation schon hat.

**Was ankommt:** die Schiffsliste deines Hangars, so wie die Erweiterung sie auf
der RSI-Seite liest. VerseKit übernimmt sie wie eine eingelesene Datei in deinen
Hangar (`hangar.json`) im Datenordner, sie bleibt auf deinem Rechner. Trägt eine
Lieferung ein Schiff aus, legt VerseKit vorher `hangar.bak.json` an. Was die
Erweiterung selbst tut, regelt ihre eigene Datenschutzerklärung im
[Repository des Hangar-Exporters](https://github.com/Drachennarr/Hangar-Exporter-Releases).

## Touch Portal

Das Plugin für Touch Portal (nur Windows) spricht nur auf deinem eigenen
Rechner (`127.0.0.1`), mit Touch Portal und mit VerseKit, und sendet nichts
nach außen. Wie Touch Portal selbst mit deinem Tablet oder Handy verbunden
ist, regelt Touch Portal.

## scmdb.net

Nur, wenn du *Mit scmdb.net verbinden* einschaltest, ab Werk aus. Dann
öffnet VerseKit einen kleinen Anschluss **nur auf deinem eigenen Rechner**
(`127.0.0.1:23456`). VerseKit selbst schickt dabei nichts ins Netz: Die
scmdb-Seite in **deinem** Browser holt sich die Angaben dort ab und trägt sie
in das scmdb-Konto ein, mit dem du angemeldet bist.

**Was die Seite bekommt:** die Namen neu erhaltener Baupläne (englisch, wie
im Katalog) und zu laufenden Aufträgen die Kennungen aus dem Spielprotokoll,
den internen Vertragsnamen, Start, Ende und wie er endete, nur aus der
laufenden Spielsitzung und mit dem Spielkanal (LIVE, PTU …). Kein Handle,
keine Pfade, keine Lagerdaten.

**Wer sonst herankommt:** Von anderen Rechnern ist der Anschluss nicht
erreichbar. Er antwortet nur auf Anfragen an `127.0.0.1` oder `localhost`,
damit keine Webseite über einen auf deinen Rechner umgelenkten Namen
herankommt, und Browser lassen nur scmdb.net die Antwort lesen. Andere
Programme auf deinem eigenen Rechner können dieselben Angaben abrufen. Was
scmdb damit tut, regelt seine eigene Datenschutzerklärung auf
[scmdb.net](https://scmdb.net).

## Kontakt

Hilfe und Fragen zum Datenschutz über den [Discord-Server](https://xharig.com/discord)
oder die [Issues](https://github.com/Xharig/VerseKit/issues),
Sicherheitsprobleme vertraulich über das
[Formular für Sicherheitshinweise](https://github.com/Xharig/VerseKit/security/advisories/new).
