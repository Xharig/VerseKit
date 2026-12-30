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
  {"id": 7, "name": "300i", "manufacturer": "Origin Jumpworks", "manufacturerCode": "ORIG", "gameClass": "ORIG_300i", "status": "flight-ready", "type": "Exploration", "role": "Luxury Touring", "size": "Small", "crewMin": 1, "crewMax": 1, "cargoScu": 8, "scmSpeed": 258, "components": [{"kind": "quantumDrive", "size": "1", "name": "Expedition", "count": 1}, {"kind": "weaponMount", "size": "3", "name": "VariPuck S3 Gimbal Mount", "count": 3}], "loaners": [], "addedAt": "2026-12-30", "removed": false, "replacedBy": null}
 ]}
```

(Die Bauteile sind hier gekürzt.)

| Feld | Bedeutung |
|---|---|
| `formatVersion` | Fassung des Aufbaus. Sie ändert sich nur, wenn sich Vorhandenes ändert oder wegfällt |
| `updatedAt` | UTC-Zeit, zu der sich zuletzt ein Schiff geändert hat |
| `id` | Nummer des Schiffs bei RSI; bleibt gleich. Die Liste ist danach sortiert |
| `name` | Name laut RSI |
| `manufacturer`, `manufacturerCode` | Hersteller und sein Kürzel laut RSI |
| `gameClass` | Klassenname im Spiel, `null`, wenn er nicht sicher bekannt ist |
| `status` | `flight-ready` oder `in-concept` |
| `type`, `role` | Art und Rolle laut RSI, z. B. `Exploration` und `Luxury Touring` |
| `size` | Größe laut RSI: `Snub`, `Small`, `Medium`, `Large`, `Capital` oder `Vehicle` |
| `crewMin`, `crewMax` | Besatzung |
| `cargoScu` | Frachtraum in SCU; `0` heißt kein Frachtraum |
| `scmSpeed` | SCM-Geschwindigkeit in m/s |
| `components` | Bauteile, siehe unten |
| `loaners` | RSI-Nummern der Leihschiffe laut Star Citizen Wiki |
| `addedAt` | Tag, an dem das Schiff in diese Liste kam; bleibt für immer |
| `removed` | `true`, wenn RSI diese Nummer nicht mehr führt |
| `replacedBy` | Nummer, unter der RSI das Schiff heute führt; nur bei alten Nummern, sonst `null` |

Was nicht bekannt ist, ist `null` beziehungsweise eine leere Liste.

### Bauteile (`components`)

Je Eintrag `{"kind": …, "size": …, "name": …, "count": …}`. `size` ist ein Text (`"1"`, bei manchen Schiffen
auch `"S"`, `"M"`, `"L"`, `"C"` oder `"V"`), `name` der Name bei RSI; Platzhalter wie `Power Plant` kommen vor.

| `kind` | Bedeutung | `count` |
|---|---|---|
| `quantumDrive` | Quantenantrieb | Stück |
| `powerPlant` | Kraftwerk | Stück |
| `cooler` | Kühler | Stück |
| `shield` | Schildgenerator | Stück |
| `weaponMount` | Waffenplätze | Waffen (Plätze mal Waffen je Platz) |
| `missileRack` | Raketenträger | Träger, nicht Raketen |

Bemannte und ferngesteuerte Türme, die RSI getrennt führt, sind nicht enthalten.

## Für Abnehmer

- **Einmal am Tag holen** reicht; öfter ändert sich nichts.
- `ETag` merken und als `If-None-Match` mitschicken: Ist die Datei unverändert, kommt `304` ohne Inhalt.
- Schiffe werden nie gelöscht. Fehlt eines bei RSI, bleibt es mit `"removed": true` stehen und kann zurückkommen.
- **Alte Nummern:** 72, 113, 114 und 125 führt RSI nicht mehr, die Schiffe gibt es weiter. Sie stehen mit
  `"removed": true` und `replacedBy` in der Liste, bitte nicht löschen. Technische Angaben stehen beim Schiff
  aus `replacedBy`; Ausgaben und Module können davon abweichen. Die Zuordnung folgt den Namen, nicht RSI.
- Es können **neue Felder** dazukommen. Unbekannte Felder bitte überlesen.
- Nicht jedes Schiff hat einen eigenen `gameClass`: Ausgaben, die im Spiel dasselbe Schiff sind (Lackierungen,
  Pakete mit Beiboot), und die meisten Konzepte stehen mit `null` darin.
- Eine Nummer in `loaners` muss nicht in `ships` stehen. Eine leere Liste heißt
  „keine oder nicht bekannt“.
- Die technischen Angaben sind die der Ship Matrix. Sie können vom Stand im Spiel abweichen.

## Herkunft und Hinweis

Nummer, Name, Hersteller, Stand und technische Angaben stammen aus der
[Ship Matrix](https://robertsspaceindustries.com/ship-matrix) von Roberts Space Industries, die Klassennamen aus
der [Star Citizen Wiki API](https://api.star-citizen.wiki), ebenso die Leihschiffe; der erste Bestand wurde gegen die Spieldaten geprüft.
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
| `type`, `role` | Type and role as RSI writes them, e.g. `Exploration` and `Luxury Touring` |
| `size` | Size as RSI writes it: `Snub`, `Small`, `Medium`, `Large`, `Capital` or `Vehicle` |
| `crewMin`, `crewMax` | Crew |
| `cargoScu` | Cargo space in SCU; `0` means none |
| `scmSpeed` | SCM speed in m/s |
| `components` | Components, see below |
| `loaners` | RSI numbers of the loaner ships according to the Star Citizen Wiki |
| `addedAt` | Day the ship came into this list; it never changes |
| `removed` | `true` if RSI no longer lists this number |
| `replacedBy` | Number under which RSI lists the ship today; only on old numbers, otherwise `null` |

What is not known is `null` or an empty list.

### Components

Each entry is `{"kind": …, "size": …, "name": …, "count": …}`. `size` is a text (`"1"`, for some ships `"S"`,
`"M"`, `"L"`, `"C"` or `"V"`), `name` is RSI's name; placeholders such as `Power Plant` occur.

| `kind` | Meaning | `count` |
|---|---|---|
| `quantumDrive` | Quantum drive | pieces |
| `powerPlant` | Power plant | pieces |
| `cooler` | Cooler | pieces |
| `shield` | Shield generator | pieces |
| `weaponMount` | Weapon mounts | guns (mounts times guns on each) |
| `missileRack` | Missile racks | racks, not missiles |

Manned and remote turrets, which RSI lists apart, are not included.

## For consumers

- **Fetching once a day** is enough.
- Keep the `ETag` and send it as `If-None-Match`: an unchanged file answers `304` without a body.
- Ships are never deleted. One that RSI no longer lists stays with `"removed": true` and may come back.
- **Old numbers:** RSI no longer lists 72, 113, 114 and 125, but the ships still exist. They carry
  `"removed": true` and `replacedBy`; please do not delete them. The technical values are those of the ship in
  `replacedBy`; editions and modules may differ. The assignment follows the names, it is not from RSI.
- **New fields** may be added. Please ignore fields you do not know.
- Not every ship has a `gameClass` of its own: editions that are the same ship in the game (paints, packages with
  a snub craft) and most concepts carry `null`.
- A number in `loaners` need not be in `ships`. An empty list means "none or not
  known".
- The technical values are those of the ship matrix. They may differ from the game.

## Sources and notice

Number, name, maker, status and technical values come from the
[ship matrix](https://robertsspaceindustries.com/ship-matrix) of Roberts Space Industries, the class names from
the [Star Citizen Wiki API](https://api.star-citizen.wiki), as do the loaners; the first list was checked against the game data.
No pictures and no descriptions are included.

VerseKit is an unofficial, non-commercial fan project for the *Star Citizen* community. It is **not affiliated
with, endorsed, sponsored, or approved by** Cloud Imperium Rights LLC, Cloud Imperium Rights Ltd., or Roberts
Space Industries. **Star Citizen®, Roberts Space Industries® and Cloud Imperium® are registered trademarks of
Cloud Imperium Rights LLC.** Ship and manufacturer names belong to their respective owners.
