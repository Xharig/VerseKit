# Empfänger der Fehlerberichte (Cloudflare Worker)

VerseKit schickt Fehlerberichte hierhin. Der Empfänger prüft sie, schwärzt ein zweites Mal und schreibt sie nach
GitHub: den technischen Teil immer in das private Repo `Xharig/VerseKit-Berichte`, Titel und Beschreibung auf
Wunsch zusätzlich als Issue in `Xharig/VerseKit`. Die Schlüssel dafür liegen nur bei Cloudflare, nie im Programm.

## Wege

| Adresse (POST) | Wer | Ergebnis |
|---|---|---|
| `/bericht` | Programme bis 5.14 | wie bisher in den Discord-Kanal, gleiche Antworten, nie nach GitHub |
| `/v2/report` | ab 5.15 | privat, auf Wunsch zusätzlich öffentlich |
| `/v2/status` | ab 5.15 | Stand und Unterhaltung, nur mit dem Geheimnis der Meldung |
| `/v2/reply` | ab 5.15 | Antwort des Melders, Bilder nur privat |

Erreichbar unter `https://bericht.xharig.com` und unter der `workers.dev`-Adresse, die ältere Programme benutzen.

## Grenzen und Schalter

| Was | Wo | Vorgabe |
|---|---|---|
| Berichte und Antworten je Absender und Minute | `[[ratelimits]] LIMIT` | 3 |
| Neue Berichte und Antworten je Absender und Tag | `SENDER_PER_DAY`, `SENDER_REPLY_PER_DAY` | 10 und 20 |
| Dasselbe je IPv6-Netz /56 eines Anschlusses (IPv6 zählt je /64 und zusätzlich je /56) | `SENDER_NET_PER_DAY`, `SENDER_NET_REPLY_PER_DAY` | 30 und 40 |
| Große Sendungen (über 1 MB oder ohne Längenangabe), die gleichzeitig angenommen werden. Darüber kommt 503 mit `Retry-After`, gezählt wird dann nichts | `UPLOADS_AT_ONCE` | 4 |
| Davon von einem Absender (nur im Arbeitsspeicher gemerkt, der Test-Empfänger erlaubt zum Messen 4) | `UPLOADS_PER_SENDER` | 2 |
| Sekunden zum Einlesen eines Formulars. Danach kommt 408, der Platz ist wieder frei | `UPLOAD_SECONDS` | 150 |
| Versuche für dieselbe Meldung je Tag | fest | 10 |
| Aufrufe an GitHub für Abfragen je Stunde, zusammen und je Absender | `STATUS_PER_HOUR`, `SENDER_STATUS_PER_HOUR` | 2500 und 200 |
| Abfragen je Absender und Minute | `[[ratelimits]] LIMIT_STATUS` | 10 |
| Veröffentlichungen aller zusammen je Stunde und Tag | `OPEN_PER_HOUR`, `OPEN_PER_DAY` | 10 und 40 |
| Berichte im privaten Repo je Tag | `INTERN_PER_DAY` | 200 |
| Antworten je Meldung und Tag, zusammen je Tag | `REPLY_PER_REPORT`, `REPLY_PER_DAY` | 10 und 60 |
| **Veröffentlichen anhalten** | Cloudflare, *Settings* → *Variables*: `PUBLISH` = `aus` | an |

Der Schalter wirkt sofort und hält auch öffentliche Antworten an. Über einer Grenze geht ein Bericht nur in das
private Repo.

## Einrichten

Nur der Besitzer der Repos richtet ein. Kein Schlüssel wird angezeigt oder in einen Chat kopiert. Das Skript kann
jederzeit abgebrochen und neu gestartet werden, es sieht zuerst nach, was schon da ist.

### Erst der Test-Empfänger

Er heißt `versekit-bericht-test`, hat einen eigenen Speicher und schreibt Öffentliches nur in das private Repo
`Xharig/VerseKit-Testbau`. Der echte Empfänger bleibt unberührt.

1. Terminal in diesem Ordner öffnen und bei Cloudflare anmelden:

   ```
   npx wrangler@4.177.0 login
   ```

2. Das Skript starten:

   ```
   node einrichten.mjs
   ```

3. Im Browser erscheint die Seite „VerseKit Meldungen“: **Weiter zu GitHub**, dort **Create GitHub App for Xharig**.
4. GitHub öffnet die Installation: **Only select repositories**, nur `VerseKit-Testbau` ankreuzen, **Install**.
5. Zurück im Terminal die Eingabetaste drücken. Das Skript prüft, dass die App nur dieses Repo sieht.
6. Dasselbe für „VerseKit Berichte intern“, dort nur `VerseKit-Berichte` ankreuzen.
7. Am Ende zeigt das Skript, wie VerseKit zum Testen gestartet wird (`VERSEKIT_BERICHT_ZIEL`). Die Testfassung muss
   auf den echten Daten laufen, eine Testkopie sendet nie. Testmeldungen stehen getrennt von den echten.

### Später das Umschalten

```
node einrichten.mjs umschalten
```

Das Skript fragt nach dem Wort `UMSCHALTEN`. Danach: die öffentliche App auf `VerseKit` umstellen und
`VerseKit-Testbau` abwählen, je App auf GitHub links **Credentials**, Reiter **Key pairs**, grüner Knopf **New key**,
die geladene Datei in das Terminal ziehen.
Das Skript prüft den Schlüssel, gibt ihn an Cloudflare, **löscht die Datei** (auch wenn es abbricht, auch mit
Strg+C) und veröffentlicht den neuen Empfänger. Gelöscht wird nur, was wie ein Schlüssel dieser App heißt
(`<slug>.*.private-key.pem`) oder was GitHub für diese App annimmt. Liegt im Download-Ordner noch eine solche Datei,
nennt das Skript sie.

Zum Schluss fragt es nach dem Wort `ABSCHALTEN`: Der Test-Empfänger hat noch Schlüssel beider Apps, und die erreichen
jetzt die echten Repositories. Das Skript setzt in `wrangler.test.toml` `workers_dev = false` und veröffentlicht ihn
so, dann antwortet er niemandem mehr. Danach nennt es je App den Fingerabdruck des Schlüssels, der bleibt. **Alle
anderen Schlüssel der App auf GitHub löschen** (unter **Credentials**, Reiter **Key pairs**, über **Delete**), das sind die Test-Schlüssel. Ein neuer Lauf von
`node einrichten.mjs` schaltet den Test-Empfänger wieder ein und braucht dann neue Schlüssel.
Danach `wrangler.toml` und `wrangler.test.toml` committen (App-IDs, keine Geheimnisse).

**Zurück zum alten Stand:**

```
node einrichten.mjs zurueck
```

Cloudflare kann nicht einfach auf die alte Fassung zurückrollen, weil die neue einen Speicher angelegt hat. Darum
veröffentlicht das Skript den alten Empfänger neu (aus Git, Ordner `.zurueck`). Er braucht `DISCORD_WEBHOOK`.

**Reihenfolge beim Umstellen:** umschalten, aus der neuen Fassung eine echte Meldung schicken und prüfen. Das
Programm erst nach dem Umschalten veröffentlichen.

`DISCORD_WEBHOOK`, der Webhook und der Kanal **bleiben**: Darüber kommen die Berichte von 5.14.0 und älter an. Erst
wenn alle mindestens auf 5.15 sind, kann beides weg.

## Schlüssel tauschen

In den Einstellungen der App auf GitHub links unter **Credentials**, Reiter **Key pairs**, mit **New key** einen neuen
Schlüssel erzeugen und den alten über **Delete** löschen. Die neue Datei an Cloudflare geben und sofort sicher löschen:

```powershell
Get-Content -Raw schluessel.pem | npx wrangler@4.177.0 secret put OPEN_APP_KEY
```

Für die private App heißt das Geheimnis `INTERN_APP_KEY`. Keine neue VerseKit-Version nötig.

## Aufbau

| Datei | Inhalt |
|---|---|
| `worker.js` | Pfade und Bremse je Absender |
| `lib/discord.js` | der alte Weg `/bericht` in den Discord-Kanal |
| `lib/desk.js` | alle Abläufe, ein Durable Object: merkt sich je Berichtsnummer die erledigten Schritte |
| `lib/github.js` | Kurzzeit-Zeichen je App, Zugang zu genau einem Repo |
| `lib/install.js` | Prüfung von Besitzer, Rechten und dem einen Repo jeder App |
| `einrichten.mjs`, `wrangler.test.toml` | Einrichtung und Test-Empfänger |
| `lib/files.js` | Größe, Typ und erste Bytes der Dateien, eigene Namen |
| `lib/text.js`, `lib/public.js` | Schwärzen, Entschärfen, der öffentliche Text |

Gespeichert werden nur erledigte Schritte, Zähler und Hashes, weder IP-Adressen noch Berichtstexte. Die Zähler je
Absender stehen unter einem Hash aus Adresse und Zufallswert des Tages und werden am Ende des Tages (UTC) gelöscht.

## Prüfen

```
node --test
```
