# Schiffsliste: alle Star-Citizen-Schiffe als JSON

*English version below.*

VerseKit stellt eine Liste aller Schiffe und Fahrzeuge bereit, die RSI in seiner Ship Matrix führt, flugbereite
und Konzepte. Sie wird einmal am Tag abgeglichen und wächst bei neuen Schiffen von selbst.

**Adresse:** `https://versekit.xharig.com/daten/schiffe.json`

Kein Schlüssel, keine Anmeldung.

## Aufbau

```json
{"formatVersion": 1,
 "updatedAt": "2026-12-30T00:00:00Z",
 "ships": [
  {"id": 7, "name": "300i", "manufacturer": "Origin Jumpworks", "manufacturerCode": "ORIG", "gameClass": "ORIG_300i", "status": "flight-ready", "addedAt": "2026-12-30", "removed": false}
 ]}
```

| Feld | Bedeutung |
|---|---|
| `formatVersion` | Fassung des Aufbaus. Sie ändert sich nur, wenn sich Vorhandenes ändert oder wegfällt |
| `updatedAt` | UTC-Zeit, zu der sich zuletzt ein Schiff geändert hat |
| `id` | Nummer des Schiffs bei RSI; bleibt gleich. Die Liste ist danach sortiert |
| `name` | Name laut RSI |
| `manufacturer`, `manufacturerCode` | Hersteller und sein Kürzel laut RSI |
| `gameClass` | Klassenname im Spiel, `null`, wenn er nicht sicher bekannt ist |
| `status` | `flight-ready` oder `in-concept` |
| `addedAt` | Tag, an dem das Schiff in diese Liste kam; bleibt für immer |
| `removed` | `true`, wenn RSI das Schiff nicht mehr führt |

## Für Abnehmer

- **Einmal am Tag holen** reicht; öfter ändert sich nichts.
- `ETag` merken und als `If-None-Match` mitschicken: Ist die Datei unverändert, kommt `304` ohne Inhalt.
- Schiffe werden nie gelöscht. Fehlt eines bei RSI, bleibt es mit `"removed": true` stehen und kann zurückkommen.
- Es können **neue Felder** dazukommen. Unbekannte Felder bitte überlesen.
- Nicht jedes Schiff hat einen eigenen `gameClass`: Ausgaben, die im Spiel dasselbe Schiff sind (Lackierungen,
  Pakete mit Beiboot), und die meisten Konzepte stehen mit `null` darin.

## Herkunft und Hinweis

Nummer, Name, Hersteller und Stand stammen aus der
[Ship Matrix](https://robertsspaceindustries.com/ship-matrix) von Roberts Space Industries, die Klassennamen aus
der [Star Citizen Wiki API](https://api.star-citizen.wiki); der erste Bestand wurde gegen die Spieldaten geprüft.
Bilder und Beschreibungen sind nicht enthalten.

VerseKit ist ein inoffizielles, nicht-kommerzielles Fan-Projekt für die Star-Citizen-Gemeinschaft. Es steht in
**keiner Verbindung zu** Cloud Imperium Rights LLC, Cloud Imperium Rights Ltd. oder Roberts Space Industries und
wird von ihnen weder unterstützt noch gebilligt. **Star Citizen®, Roberts Space Industries® und Cloud Imperium®
sind eingetragene Marken der Cloud Imperium Rights LLC.** Schiffs- und Herstellernamen gehören ihren jeweiligen
Eigentümern.

---

# Ship list: all Star Citizen ships as JSON

VerseKit offers a list of all ships and vehicles of RSI's ship matrix, flight-ready ones and concepts. It is
compared once a day and grows by itself when a ship is added.

**Address:** `https://versekit.xharig.com/daten/schiffe.json`

No key, no login.

## Fields

| Field | Meaning |
|---|---|
| `formatVersion` | Version of the layout. It changes only if something existing changes or goes away |
| `updatedAt` | UTC time of the last change to any ship |
| `id` | RSI's number of the ship; it stays. The list is sorted by it |
| `name` | Name as RSI writes it |
| `manufacturer`, `manufacturerCode` | Maker and its code as RSI writes them |
| `gameClass` | Class name in the game, `null` if it is not known for certain |
| `status` | `flight-ready` or `in-concept` |
| `addedAt` | Day the ship came into this list; it never changes |
| `removed` | `true` if RSI no longer lists the ship |

## For consumers

- **Fetching once a day** is enough.
- Keep the `ETag` and send it as `If-None-Match`: an unchanged file answers `304` without a body.
- Ships are never deleted. One that RSI no longer lists stays with `"removed": true` and may come back.
- **New fields** may be added. Please ignore fields you do not know.
- Not every ship has a `gameClass` of its own: editions that are the same ship in the game (paints, packages with
  a snub craft) and most concepts carry `null`.

## Sources and notice

Number, name, maker and status come from the
[ship matrix](https://robertsspaceindustries.com/ship-matrix) of Roberts Space Industries, the class names from
the [Star Citizen Wiki API](https://api.star-citizen.wiki); the first list was checked against the game data.
No pictures and no descriptions are included.

VerseKit is an unofficial, non-commercial fan project for the *Star Citizen* community. It is **not affiliated
with, endorsed, sponsored, or approved by** Cloud Imperium Rights LLC, Cloud Imperium Rights Ltd., or Roberts
Space Industries. **Star Citizen®, Roberts Space Industries® and Cloud Imperium® are registered trademarks of
Cloud Imperium Rights LLC.** Ship and manufacturer names belong to their respective owners.
