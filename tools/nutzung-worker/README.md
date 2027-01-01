# Nutzungszähler und Statistik (Cloudflare Worker)

VerseKit meldet sich höchstens einmal am Tag hier — ohne Kennung. Der Worker
zählt je Tag, wie viele Installationen sich gemeldet haben, und zeigt das in
einer privaten Übersicht. Was genau gemeldet wird, steht in `PRIVACY.md`
(Abschnitt *Nutzung zählen*) und in `crates/versekit-core/src/usage.rs`.

| Adresse | Wofür | Wer kommt ran |
|---|---|---|
| `nutzung-versekit.xharig.com/ping` | nimmt die tägliche Meldung an | jeder VerseKit (nur `POST`, nur geprüfte Felder) |
| `statistik-versekit.xharig.com` | die Übersicht mit den Charts | nur du — Cloudflare Access davor, der Worker prüft zusätzlich selbst |
| `xharig.com/windows`, `xharig.com/linux` | Download-Knöpfe der Webseite: zählen Tag, System, Land, dann Weiterleitung zu GitHub | jeder; Vorschau-Roboter, `curl` und schnelle Wiederholungen zählen nicht |

⚠ Für die Kurzlinks dürfen in Cloudflare **keine** Weiterleitungsregeln mit
denselben Pfaden mehr stehen — Weiterleitungsregeln laufen vor Workern.

## Was durchgeht

| Prüfung | Grenze |
|---|---|
| Pfad und Methode | nur `POST /ping` |
| Größe | höchstens 24 KB (`MAX_BYTES` = 24576) — die größte Meldung, die das Programm bauen kann (jede Seite mit jedem Weg und jeder Klickstufe, alle Fehlgriff-Paare, alle Felder ab 5.8.2), braucht rund 21,5 KB (Prüfung im Test) |
| Felder | nur `v`, `os`, `ui`, `game`, `tr`, `rc`, `mods`, `overlay`, `autostart`, `update`, `view`, `tiles_off`, `alter`, `pages`, `entry`, `clicks`, `misses`, `actions`, ab 5.8.2 `pause`, `funktionen`, `einrichtung`, `fenster` — jedes andere Feld: abgelehnt, ebenso die ganze Meldung |
| Werte | Version `1.2.3(-rcN)`, System `windows`/`linux`, Sprachen zwei Kleinbuchstaben, Ja/Nein als echte Wahrheitswerte (`rc`, `autostart`, `update`), Bereiche nur Kleinbuchstaben (höchstens 12), Ansicht `karten`/`reiter`, Kacheln nur aus `TILES`, Alter ganze Zahl 0–60 |
| Seitenzähler | nur Seiten-Kennungen aus `pages.js`, Wege nur aus `ROUTES` und `ROUTES_V5`, Klickstufen 0–10, Fehlgriff-Paare `a>b` mit zwei verschiedenen bekannten Seiten (höchstens 20), Handlungen nur aus `ACTIONS` und `SEARCH`, jede Zahl eine ganze Zahl von 1 bis 9999 |
| Felder ab 5.8.2 | `pause` ganze Zahl 0–92; `funktionen` nur Kennungen aus `EVENTS`, `fenster` nur Stufen aus `WINDOW_STEPS`, jede Zahl 1 bis 9999; `einrichtung` Liste nur aus `SETUP_STEPS`, ohne Doppelte |
| Menge | 5 je Absender und Minute |
| gespeichert | nur Zähler je Tag — keine IP, keine Stadt; das Land ist Cloudflares Kürzel. Seitenzähler und die Tabellen ab 5.8.2 stehen für sich, **nicht** verknüpft mit Version, Land oder System. Einzige Verknüpfung: Funktion × grobe Altersgruppe (drei Gruppen, die Übersicht zeigt eine Gruppe erst ab 5 Meldungen; das sind Tagesmeldungen, nicht 5 verschiedene Installationen) |

### Die Felder der Meldung

| Feld | Inhalt | Tabelle |
|---|---|---|
| `v`, `os` | Programmversion, System | `tage` (mit Land) |
| `ui`, `game` | Sprache der Oberfläche und des Spiels | `merkmale` |
| `tr` | gewählte Übersetzung von LIVE als Kennung der Quelle (`dymerz_de`, `original`, `eigene`, `ungewaehlt` = nie gewählt, `nicht_anfassen`; vor 5.6 `keine` für beides), nie eine Adresse | `merkmale` |
| `rc`, `autostart`, `update` | Testversionen, Autostart, Auto-Update (ja/nein) | `merkmale` |
| `mods`, `overlay` | eingeschaltete Bereiche, Overlay-Betrieb | `merkmale` |
| `sd_verbunden`, `tp_verbunden` | war das Stream-Deck- bzw. Touch-Portal-Plugin seit dem Start des Programms verbunden (ja/nein); fragt es nach dem Start noch nicht und sind drei Minuten nicht um, steht der Stand des letzten Laufs darin, beim ersten Lauf fehlt das Feld; ältere Meldungen ohne das Feld zählen als „unbekannt“, nie als „nein“ (ab VerseKit 5.12) | `merkmale` |
| `sd_version` | Fassung des Stream-Deck-Plugins (drei oder vier Zahlen), nur bei verbundenem Plugin; die Seite zählt nach den ersten drei Zahlen zusammen | `merkmale` |
| `view` | Ansicht des Hauptfensters (`karten`, `reiter`) | `merkmale` (als `ansicht`) |
| `tiles_off` | ausgeblendete Kacheln der Startseite, nur Kennungen aus `TILES` | `merkmale` (als `kachel_aus`) |
| `pages` | Aufrufe je Seite, `{"liste": 12}` | `seiten` |
| `entry` | Weg je Seite, `{"laeden": {"seitenleiste": 3}}`; ab VerseKit 5 auch der Weg `suche` (Seite über das Suchfeld oder den Menüfilter geöffnet) | `seiten_wege` |
| `clicks` | Klicks bis zur Zielseite als Verteilung, `{"laeden": {"2": 5}}` (10 = 10 oder mehr) | `seiten_klicks` |
| `misses` | Fehlgriff → nächstes Ziel, `{"verkauf>laeden": 7}` | `seiten_fehlgriffe` |
| `actions` | wie oft eine Handlung genutzt wurde, `{"lager_scan": 2}` — nur Kennungen aus `ACTIONS`; ab VerseKit 5 dazu `suche_benutzt` (wie oft gesucht wurde) und `suche_ohne_treffer` (wie oft die Suche nichts fand), nur die Anzahl, nie das Suchwort (`SEARCH` in `pages.js`) | `seiten_handlungen` |
| `alter` | ab VerseKit 5.2: Alter der Installation in ganzen Tagen. Fassungen vor 5.10.0 melden 0–30 und 31 = älter, ab 5.10.0 0–59 und 60 = älter. Fehlt es, gilt die Meldung trotzdem | `installationen_alter` (nur Tag, Alter, Anzahl); dazu die Altersgruppe in `meldungen_gruppe` |
| `pause` | ab 5.8.2: ganze Tage seit der letzten eigenen Meldung, 0–92 (92 = so lange oder länger). Fehlt bei der allerersten Meldung | `meldungen_pause` (-1 = Feld fehlt bei einer Fassung vor 5.8.2, -2 = fehlt bei 5.8.2 oder neuer, also erste Meldung) |
| `funktionen` | ab 5.8.2: wie oft etwas außerhalb der Seitenaufrufe geschah, `{"overlay_gezeigt": 4}` (`EVENTS`) | `ereignisse` (Summen) |
| `einrichtung` | ab 5.8.2: geschaffte Anfangsschritte als Liste, `["spielordner"]` (`SETUP_STEPS`) | `einrichtung`, nur bei `alter` ≤ 7; Zeile `_basis` = Anzahl solcher Meldungen mit dem Feld |
| `fenster` | ab 5.8.2: wie lange das Hauptfenster je Öffnen offen war, als Stufen, `{"1_5": 2}` (`WINDOW_STEPS`) | `fenster` (Summen) |

Aus jeder Meldung, auch älterer Fassungen, rechnet der Worker außerdem, welche
Funktionen (`FEATURES` in `pages.js`) sie genutzt hat: eine ihrer Seiten auf
einem anderen Weg als `start` geöffnet, oder eine ihrer Handlungen oder
Ereignisse kommt vor. Je genutzter Funktion +1 in `funktionen_nutzer` (mit
Altersgruppe `neu` 0–6, `dabei` 7–29, `treu` 30+, sonst `unbekannt`). Jede
Meldung zählt einmal in `meldungen_gruppe` und `meldungen_pause`; das ist die
Grundmenge für alle Anteile.

**Wiederkehr (Tabelle `rueckkehr`, „kam in Woche 2 wieder“):** Beim Eingang einer
Meldung mit `alter` entscheidet der Worker aus Alter k und Pause p, ob sie die
erste ihrer Installation in einem Fenster nach dem Start ist (Woche 1 = Alter 1–6,
Woche 2 = Alter 7–13; erste, wenn k − p vor dem Fenster liegt). Gespeichert wird nur
ein Zähler je Starttag (Tag der Meldung minus Alter) und Fenster (`w1`, `w2`),
dazu `w1x`/`w2x` (Meldung im Fenster ohne `pause`, ältere Fassung) und `w1a`/`w2a`
(jede Meldung im Fenster), damit die Übersicht die Vollständigkeit prüfen kann.
Kein Alter, keine Pause, keine Kennung. Die Zahlen gibt es erst ab dem Tag in
`ablage` (Schlüssel `rueckkehr_ab`, der Worker setzt ihn beim ersten Schreiben);
ein Starttag zählt erst, wenn sein Fenster ganz danach liegt und vorbei ist, und
nur, wenn bei höchstens 5 % der Meldungen im Fenster die Pause fehlt. Monat 2
(Fenster `m2`, Tag 30–59) zählt nur Meldungen ab 5.10.0 (`AGE60_SINCE`): ältere
Fassungen melden das Alter nur bis 31, ihr 31 hieße „31 oder älter“. Die Übersicht
zeigt Monat 2 erst, wenn an jedem Tag bis gestern mindestens 95 % der Meldungen von
Fassungen ab 5.10.0 kamen (`modernSince`) und das Fenster ganz danach liegt; bis dahin
steht dort „ab 5.10.0“.

Die Kurzlinks `xharig.com/windows` und `/linux` zählen außerdem ein
Kanal-Kennzeichen `?ref=<kanal>` (nur `a`–`z`, höchstens 20 Zeichen, sonst
verworfen) in `downloads_kanal`, ohne System und Land. Die Weiterleitung bleibt
dieselbe.

Dasselbe Kennzeichen zählt auch für Besuche der Webseite: Ruft jemand
`versekit.xharig.com/?ref=<kanal>` auf, schickt das kleine Skript
`assets/besuch.js` (extern, kein Inline-Code) einmal beim Laden
`GET https://nutzung-versekit.xharig.com/besuch?ref=<kanal>` ab. Der Worker
zählt je Tag und Kanal in `besuche` (gleiche Regel `REF_RE` wie bei den
Downloads, Ungültiges gibt 400 und wird verworfen). Ohne `?ref=` sendet die
Seite nichts. Roboter zählen nicht, dieselbe Adresse höchstens 5 Mal je Minute;
keine IP, kein Land, keine Kennung, kein Cookie. Die Übersicht zeigt unter
„Woher kommen Neue?" alle Kanäle des gewählten Zeitraums mit
Downloads und Besuchen, dazu „ohne Kennzeichen". Die Seite braucht in der
Content-Security-Policy (Cloudflare-Regel `VerseKit-Schutz-Header`) im
`connect-src` die Adresse `https://nutzung-versekit.xharig.com`.

## Aufbau der Übersicht

Links eine Seitenleiste (auf dem Handy oben), rechts nur die gewählte Seite, für
EINEN Zeitraum oben (7, 30, 90 volle Tage bis gestern oder eigener von/bis) mit
Vergleich zum gleich langen Vorzeitraum. Die gewählte Seite steht in der Adresse
(`#wachstum-bleiben`), wird gemerkt, und die Zurück-Taste geht zurück.

| Gruppe | Seiten |
|---|---|
| (oben) | **Auf einen Blick**: vier Kacheln „Wächst VerseKit? / Kommen Updates an? / Was wird genutzt? / Wo hakt es?“, Klick springt in den Bereich |
| Wachstum | Nutzer und Neue · Aktive je Tag und Woche · Bleiben sie? · Woher kommen Neue? (mit Ländern) |
| Updates | Update-Annahme (mit Downloads je Tag) · Meldungen je Version · Downloads je Version |
| Nutzung | Funktionen · Sprache und Übersetzung · Module und Einstellungen · Seiten und Wege · Handlungen und Ereignisse |
| Probleme | Größte Hürden · Klicks bis zum Ziel · Fehlgriffe · Suche |
| Rohdaten | alle Rohlisten in einer Tabelle mit Suchfeld und sortierbaren Spalten |

Listen zeigen zuerst fünf Zeilen („Alle zeigen (N)“), „So wird gezählt“ ist ein
Knopf je Karte, Zeilen mit Einzelheiten sind klickbar. Die Filter Plattform und
Version greifen nur, wo die Daten sie tragen (`tage` kennt System und Version);
sonst sagt die Karte sichtbar, dass der Filter dort nicht greift. Sprache ist
kein Filter, sie wird getrennt gezählt. Welcher Baustein wo steht:
`PRUEFLISTE.md`.

Die Rechnungen stehen als reine Funktionen in `erfolg.js` und sind in
`worker.test.mjs` geprüft. `/daten?tage=N` liefert die Tage ab heute minus N,
Tage, Merkmale, Kurzlinks und die Tabellen ab 5.8.2 doppelt so weit zurück
(Vorzeitraum), das Alter bis an den Anfang des Vorzeitraums und mindestens
N + 31 Tage (Tag 30 der ältesten Startwoche), die Pausen mindestens 31 Tage,
Funktionen und ihre Grundmenge mindestens 12 Wochen (Wochenverlauf).

Was „Klick", „Ziel" und „Fehlgriff" heißen, steht in `crates/versekit-core/src/usage.rs`.
Kommt eine neue Seite ins Programm, gehört sie in `pages.js` — der Selbsttest
(Prüfung 315) meldet jede Abweichung. Dasselbe gilt für `ACTIONS` gegen
`page_usage.ACTIONS` (Prüfung 349).

**Verschiedene Nutzer und Meldungen je Version.** Verschiedene Nutzer zählt erst ab
dem ersten Tag, an dem Meldungen das Feld `pause` trugen (5.8.2); ein Fenster davor
wird dort abgeschnitten und zeigt „seit TT.MM. (n Tage)". Beide Zahlen sind
Untergrenzen, 30 Tage ist nie kleiner als 7 Tage. Die Anteile je Funktion zählen
ebenfalls nur ab dem ersten Tag mit diesen Zahlen. „Meldungen je Version" ist nach
Anteil sortiert und nennt, seit wann die Version draußen ist.

## Aktive laut Abruf (ab VerseKit 5.15.0)

Jede veröffentlichte Installation ruft einmal je UTC-Tag die Datei `aktiv.json` des Releases ihrer Version ab,
ohne Anmeldung und ohne weitere Angaben. An diesen Worker geht dabei nichts: Er liest stündlich den Zählerstand
von GitHub, hält ihn je Tag und Version in `aktiv_stand` fest und zeigt den Unterschied als „Aktive laut Abruf“.
Einrichten: `schema.sql` einspielen, dann den Worker hochladen. Wird er erst nach dem Release hochgeladen, geht
kein Abruf verloren, nur die Aufteilung auf die Tage davor (der erste Stand ist als unvollständig gekennzeichnet).

## Tabellen einspielen und hochladen (Reihenfolge!)

Die Seiten-Tabellen, die Erfolgs-Tabellen (`downloads_kanal`, `besuche`,
`installationen_alter`), die Wiederkehr (`rueckkehr`) und die sechs Tabellen ab 5.8.2 (`meldungen_pause`,
`meldungen_gruppe`, `funktionen_nutzer`, `ereignisse`, `einrichtung`,
`fenster`) kommen über `schema.sql` dazu. Die Datei legt nur an, was fehlt
(`CREATE TABLE IF NOT EXISTS`), vorhandene Tabellen und Zahlen bleiben unberührt.

**Reihenfolge:** 1. `schema.sql` einspielen, 2. Worker hochladen, und zwar
beides, **bevor** ein VerseKit mit den Feldern ab 5.8.2 erscheint. Ein alter
Worker lehnt Meldungen mit `pause`, `funktionen`, `einrichtung` oder `fenster`
ab (unbekanntes Feld → 400), dann fehlen diese Installationen ganz.

```
npx wrangler d1 execute versekit-nutzung --remote --file=schema.sql
npx wrangler deploy
```

Die Felder `sd_verbunden`, `sd_version` und `tp_verbunden` brauchen keine neue Tabelle und keine Änderung an
`schema.sql`: Sie landen in `merkmale`. Es gilt trotzdem dieselbe Reihenfolge, nur ohne Schritt 1: **zuerst den Worker
hochladen** (`npx wrangler deploy`), dann erscheint ein VerseKit mit den Feldern. Ein alter Worker lehnt sie als
unbekanntes Feld ab; VerseKit schickt dann dieselbe Meldung ohne sie noch einmal, es geht also keine Installation verloren.

Fehlen die Tabellen doch, zählt der Worker die Installation trotzdem; nur die
Seitenzähler bzw. die Zahlen ab 5.8.2 dieser Meldung gehen verloren (Grund in
`ablage`, Schlüssel `fehler_seiten` bzw. `fehler_59`).

## Übersicht absichern — zwei Schlösser

1. **Cloudflare Access** vor `statistik-versekit.xharig.com`: Ohne Anmeldung über
   GitHub erreicht keine Anfrage den Worker.
2. **Der Worker prüft das Access-Zeichen selbst** (`verifyAccess`):
   Unterschrift, Zielgruppe (AUD), Aussteller, Ablauf und die erlaubte
   Mail-Adresse. Fehlt eine Einstellung, bleibt die Tür zu. Die Übersicht gibt
   es **nur** unter `statistik-versekit.xharig.com` — nicht über `workers.dev`, nicht
   über `nutzung-versekit.xharig.com`.

Die Seite lädt nichts von außen; eine strenge Content-Security-Policy lässt
nur das eigene Skript dieser Antwort zu.

## Einrichten (einmalig)

Alle Befehle in diesem Ordner (`tools/nutzung-worker`) in einem Terminal.

1. **Anmelden:** `npx wrangler login` — der Browser öffnet sich, bei
   Cloudflare bestätigen.
2. **Datenbank anlegen:** `npx wrangler d1 create versekit-nutzung` — die
   ausgegebene `database_id` in `wrangler.toml` bei `database_id` eintragen.
3. **Tabellen anlegen:**
   `npx wrangler d1 execute versekit-nutzung --remote --file=schema.sql`
4. **Worker hochladen:** `npx wrangler deploy` — legt auch die beiden
   Adressen `nutzung-versekit.xharig.com` und `statistik-versekit.xharig.com` an.
5. **GitHub als Anmeldung vorbereiten** (github.com):
   Profilbild oben rechts → *Settings* → ganz unten links *Developer settings*
   → *OAuth Apps* → *New OAuth App*.
   - *Application name*: `VerseKit-Statistik`
   - *Homepage URL*: `https://statistik-versekit.xharig.com`
   - *Authorization callback URL*: `https://<team>.cloudflareaccess.com/cdn-cgi/access/callback`
     (`<team>` legst du in Schritt 6 fest — erst Schritt 6 bis zum Teamnamen
     machen, dann hier eintragen)
   - *Register application* → *Client ID* kopieren → *Generate a new client
     secret* → kopieren und sicher ablegen (GitHub zeigt es nur einmal).
6. **Cloudflare Zero Trust** (dash.cloudflare.com → links *Zero Trust*):
   - Beim ersten Mal einen **Teamnamen** wählen, z. B. `xharig` → ergibt
     `xharig.cloudflareaccess.com`. Tarif **Free** (bis 50 Nutzer).
   - *Settings* → *Authentication* → *Login methods* → *Add new* → **GitHub**
     → Client ID und Client secret aus Schritt 5 einfügen → *Save* → *Test*.
   - *Access* → *Applications* → *Add an application* → **Self-hosted**:
     Name `VerseKit-Statistik`, Domain `statistik-versekit.xharig.com`, Sitzungsdauer
     z. B. 24 Stunden. Unter *Identity providers* nur **GitHub** anhaken.
   - Richtlinie: Name `VerseKit-Statistik-nur-ich`, Action **Allow**,
     Include → **Emails** → deine GitHub-Mail-Adresse.
   - Speichern, dann in der Anwendung unter *Overview* die
     **Application Audience (AUD) Tag** kopieren.
7. **Die drei Angaben als Geheimnisse setzen** (landen nur bei Cloudflare):

   ```
   npx wrangler secret put TEAM_DOMAIN
   npx wrangler secret put POLICY_AUD
   npx wrangler secret put ERLAUBTE_MAIL
   ```

   Eingaben: `<team>.cloudflareaccess.com`, die AUD-Kennung, die Mail-Adresse
   aus Schritt 6.
8. **Abmelden:** `npx wrangler logout`.
9. **Prüfen:** `https://statistik-versekit.xharig.com` öffnen → GitHub-Anmeldung →
   Übersicht. In einem privaten Fenster ohne Anmeldung muss die
   Access-Anmeldeseite kommen, nie die Zahlen.

## GitHub-Besucher

Die Seite „Wachstum › GitHub-Besucher“ zeigt, was GitHub zum Repo zählt (Traffic): Aufrufe und Personen je Tag, die zehn häufigsten Quellen und Seiten. GitHub hält nur 14 Tage vor.

- Der stündliche Lauf holt die Zahlen **einmal am Tag** (UTC). Scheitert ein Abruf, wird nichts geschrieben und der nächste Lauf versucht es wieder.
- `github_tage`: eine Zeile je Tag, derselbe Tag wird **überschrieben** (GitHub berichtigt den jüngsten Tag).
- `github_herkunft`: Quellen und Seiten je Abruftag, jede Zeile ist die Summe der 14 Tage davor. Nie über Abrufe addieren.
- **Schlüssel:** GitHub → *Settings* → *Developer settings* → *Fine-grained tokens* → *Generate new token*; *Repository access* → *Only select repositories* → nur dieses Repo; *Repository permissions* → *Administration* → **Read-only**, sonst nichts. Dann `npx wrangler secret put GITHUB_TRAFFIC_TOKEN`. Er ist getrennt von `GITHUB_TOKEN` (dem Schlüssel für die Downloads), damit dieser keine Rechte bekommt. Er läuft ab; dann steht auf der Seite „Antwort 401“.
- Ohne das Geheimnis fragt der Worker nichts, und die Seite sagt es.
- **Reihenfolge beim Einrichten:** 1. `schema.sql` einspielen, 2. Geheimnis setzen, 3. `npx wrangler deploy`.

## Mitschreiben und Sicherung

- **Stündlich** (Zeitplan in `wrangler.toml`) hält der Worker je Version
  den **höchsten je gesehenen** Download-Stand fest (`download_bestand`) und
  schreibt bzw. überschreibt die Tageszeile (`download_verlauf`). Gelöschte
  Releases bleiben so erhalten; daraus entstehen „Downloads gesamt (mit
  gelöschten)" und „Downloads je Tag". Antwortet GitHub nicht, wird nichts
  geschrieben; der nächste Lauf holt es nach.
- **GitHub-Abrufgrenze:** Ohne Anmeldung erlaubt GitHub 60 Abrufe je Stunde und
  Absender-IP — Worker teilen sich ihre IPs mit anderen, die Grenze ist also
  schnell erreicht (Antwort 403, Grund steht in der Tabelle `ablage` unter
  `fehler`). Mit einem Zeichen sind es 5000 je Stunde:
  GitHub → *Settings* → *Developer settings* → *Fine-grained tokens* →
  *Generate new token*, *Repository access* → *Public repositories*, keine
  weiteren Rechte. Dann `npx wrangler secret put GITHUB_TOKEN` und das Zeichen
  einfügen. Ohne das Geheimnis fragt der Worker wie bisher ohne Anmeldung.
- **Sicherung außerhalb von Cloudflare:** `GET statistik-versekit.xharig.com/export`
  liefert alle Tabellen, auch die Seiten-Tabellen und die Tabellen ab 5.8.2. Erlaubt ist das dem Eigentümer **und** einem
  Cloudflare-Access-Dienst-Zeichen, dessen Client-ID als Geheimnis
  `SERVICE_ID` hinterlegt ist — dieses Zeichen darf **nur** `/export`, nicht
  die Übersicht. Abgeholt wird es von einem Skript außerhalb dieses Repos.

Einrichten des Dienst-Zeichens (Cloudflare Zero Trust):
1. *Zugriffssteuerungen* → *Dienstanmeldeinformationen* → *Diensttoken
   erstellen*, Name z. B. `VerseKit-Statistik-Sicherung`, Dauer nach Wahl.
   Client-ID und Client-Secret sicher ablegen — das Secret erscheint nur einmal.
2. In der Access-Anwendung der Übersicht eine zweite Richtlinie: Aktion
   **Service Auth**, Einschließen → **Service Token** → das eben erstellte.
3. `npx wrangler secret put SERVICE_ID` → die **Client-ID** (nicht das Secret).

## Aussehen der Übersicht

Die Seite trägt das gemeinsame Design der Webseiten. Alles liegt im Worker, nichts
kommt von außen (strenge Content-Security-Policy, Skript und Stil nur mit
Einmal-Wert, Schrift und Symbol als Daten-Adressen, `font-src data:`):

| Datei | Inhalt |
|---|---|
| `dashboard.js` | Hülle der Seite und Stil dieser einen Seite |
| `client.js` | Skript im Browser (Zahlen, Diagramme, Tabellen) |
| `basis.js` | das gemeinsame Aussehen, **unverändert** aus der Mutterkopie der Webseiten; nie hier ändern |
| `schrift.js` | die Schrift Xharig Sans als Daten-Adresse |

Wie die Webseiten ändern sich `basis.js` und `schrift.js` nur, wenn sich die
Mutterkopie ändert; dann dort kopieren, nicht hier anpassen.

## Prüfen (Code)

```
node --test
```
