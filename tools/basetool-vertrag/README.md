# Basetool-Vertrag (Exchange API v1)

Die Datenformate, über die VerseKit einmal mit dem **KRT Profit Basetool**
Baupläne, Lager und Schiffe abgleicht. Übernommen aus dem Basetool-Repo, damit
der Selbsttest ohne Netz prüfen kann, ob VerseKit genau dieses Format schreibt.

| | |
|---|---|
| Quelle | [github.com/krt-profit/basetool](https://github.com/krt-profit/basetool) |
| Stand | Tag `v1.30.0`, Commit `c1d2c407c80924dd0dde6559023690b6ecfd5f08` (17.12.2026): alle Schemas, alle Beispiele und `fehlercodes.md`. Gegenüber v1.27.10 neu: das Feld `rsiName` in `item-ref` (Schiffstyp nach dem Namen aus dem RSI-Shop) mit zwei Beispielen |
| Stand der Handelsrouten | `main`, Commit `b43c5d773b44f5175a8db387ed9b0de0ea043a3e` (27.12.2026), **noch nicht veröffentlicht**: die Schemas und Beispiele `trade-route-*`, `trade-place`, `saved-trade-route*` und `stop-rating*` und die Zeilen in `fehlercodes-handelsrouten.md`. Nach der Veröffentlichung im Basetool gegen das Tag abgleichen |
| Lizenz | GPL-3.0 — wie VerseKit |
| Urheber | greluc (KRT) und die Mitwirkenden am Basetool |

| Ordner | Herkunft im Basetool |
|---|---|
| `v1/schemas/` | `ingest/src/main/resources/exchange/v1/schemas/` |
| `v1/beispiele/` | `docs/exchange/examples/v1/` (je Format `valid/` und `invalid/`) |
| `v1/fehlercodes.md` | `docs/exchange/errors.md` |
| `v1/fehlercodes-handelsrouten.md` | `docs/exchange/errors.md`, nur die Zeilen `TRADE_ROUTE*` |

Ein Ordner `<format>--<teil>` in `beispiele/` meint den Teil
`<format>.schema.json#/$defs/<teil>`.

**Nicht von Hand ändern.** Ändert sich der Vertrag drüben, werden die Dateien
neu übernommen und der Commit oben nachgetragen. Innerhalb von v1 darf das
Basetool laut eigener Regel nur ergänzen, nie etwas wegnehmen.

Die Python-Fassung prüfte gegen diese Dateien (`tools/selbsttest.py`, `tools/schema_pruefen.py`). In der Rust-Fassung prüft `crates/versekit-core/tests/basetool_vertrag.rs`, dass jedes Beispiel unter `valid/` zu seinem Schema passt und jedes unter `invalid/` nicht (ohne Netz). Die Prüfung bricht bei jedem Schlüsselwort ab, das sie nicht kennt; `uri` und `uri-reference` prüft sie nicht. Was VerseKit selbst sendet, prüft bisher nur `crates/versekit-core/tests/basetool_trade_routes.rs` gegen die Schemas, für die Handelsrouten.
