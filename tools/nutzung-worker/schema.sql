-- Zähler je Tag (UTC). Keine Kennung, keine IP — nur „wie viele".
-- Einspielen: npx wrangler d1 execute versekit-nutzung --remote --file=schema.sql
-- ⚠ Jede Tabelle mit IF NOT EXISTS und nur CREATE: Die Datei lässt sich
-- jederzeit erneut einspielen, vorhandene Tabellen und Zeilen bleiben
-- unberührt (Prüfung in worker.test.mjs).

-- Aktive Installationen je Tag, Programmversion, System und Land. Das Land ist
-- das Kürzel, das Cloudflare selbst aus der Anfrage ableitet
-- (`request.cf.country`) — keine Stadt, keine Region.
CREATE TABLE IF NOT EXISTS tage (
  tag     TEXT    NOT NULL,
  version TEXT    NOT NULL,
  system  TEXT    NOT NULL,
  land    TEXT    NOT NULL,
  n       INTEGER NOT NULL,
  PRIMARY KEY (tag, version, system, land)
);

-- Downloads über die Kurzlinks xharig.com/windows und xharig.com/linux, je
-- Tag, System und Land. Downloads direkt auf GitHub und Auto-Updates sieht
-- hier niemand — GitHub verrät kein Land.
CREATE TABLE IF NOT EXISTS downloads (
  tag     TEXT    NOT NULL,
  system  TEXT    NOT NULL,
  land    TEXT    NOT NULL,
  n       INTEGER NOT NULL,
  PRIMARY KEY (tag, system, land)
);

-- Woher ein Download über die Kurzlinks kam: das Kennzeichen `?ref=<kanal>`
-- am Link (nur a–z, höchstens 20 Zeichen, sonst verworfen), je Tag. Bewusst
-- NICHT mit System oder Land verknüpft.
CREATE TABLE IF NOT EXISTS downloads_kanal (
  tag   TEXT    NOT NULL,
  kanal TEXT    NOT NULL,
  n     INTEGER NOT NULL,
  PRIMARY KEY (tag, kanal)
);

-- Besuche der Webseite mit Kennzeichen: `versekit.xharig.com/?ref=<kanal>`
-- meldet sich einmal beim Laden an `/besuch?ref=<kanal>` (nur a–z, höchstens
-- 20 Zeichen, sonst verworfen), je Tag. Ohne Kennzeichen wird nichts
-- gezählt. Keine IP, keine Kennung, kein Cookie; bewusst NICHT mit Land
-- oder System verknüpft.
CREATE TABLE IF NOT EXISTS besuche (
  tag   TEXT    NOT NULL,
  kanal TEXT    NOT NULL,
  n     INTEGER NOT NULL,
  PRIMARY KEY (tag, kanal)
);

-- Alter der meldenden Installationen in Tagen (vor 5.10.0: 0–30, 31 = älter;
-- ab 5.10.0: 0–59, 60 = älter), je Tag.
-- Ab VerseKit 5.2. Daraus: neue Installationen (Alter 0) und wer nach 7
-- Tagen noch dabei ist (Alter 7). Keine Kennung, NICHT mit `tage` verknüpft.
CREATE TABLE IF NOT EXISTS installationen_alter (
  tag  TEXT    NOT NULL,
  tage INTEGER NOT NULL,
  n    INTEGER NOT NULL,
  PRIMARY KEY (tag, tage)
);

-- Weitere Merkmale, je eines für sich gezählt (Sprache, Testversionen,
-- Bereiche, Overlay, Autostart). Bewusst NICHT mit der Tabelle oben
-- verknüpft: Kombinationen würden kleine Gruppen erkennbar machen.
CREATE TABLE IF NOT EXISTS merkmale (
  tag     TEXT    NOT NULL,
  merkmal TEXT    NOT NULL,
  wert    TEXT    NOT NULL,
  n       INTEGER NOT NULL,
  PRIMARY KEY (tag, merkmal, wert)
);

-- Zuletzt geholte GitHub-Zahlen (je Seite mit ETag, dazu die Gesamtliste).
-- Antwortet GitHub nicht, zeigt die Übersicht diese — mit ihrer Uhrzeit.
CREATE TABLE IF NOT EXISTS ablage (
  schluessel TEXT    PRIMARY KEY,
  inhalt     TEXT    NOT NULL,
  zeit       INTEGER NOT NULL
);

-- Höchster je gesehener Stand je Version — sinkt nie, auch wenn ein Release
-- gelöscht wird (Prinzip von _Tools/downloads-mitschreiben.py, dessen Bestand
-- seit 06.09.2026 hier übernommen ist). `gesamt` kann größer sein als
-- windows + linux: Für übernommene Altdaten ist die Aufteilung unbekannt.
CREATE TABLE IF NOT EXISTS download_bestand (
  version         TEXT    PRIMARY KEY,
  windows         INTEGER NOT NULL DEFAULT 0,
  linux           INTEGER NOT NULL DEFAULT 0,
  gesamt          INTEGER NOT NULL DEFAULT 0,
  veroeffentlicht TEXT,
  vorab           INTEGER NOT NULL DEFAULT 0,
  erstmals        TEXT    NOT NULL,
  zuletzt         TEXT    NOT NULL
);

-- Ein Eintrag je Tag: Summen wie in verlauf.csv. `je_gesehen` sinkt nie —
-- daraus ergeben sich die Downloads je Tag.
-- Active installations: the download count of `aktiv.json` per version, the last one read on each day. The active
-- ones of a day are the difference to the count before.
CREATE TABLE IF NOT EXISTS aktiv_stand (
  tag     TEXT    NOT NULL,
  version TEXT    NOT NULL,
  stand   INTEGER NOT NULL,
  PRIMARY KEY (tag, version)
);

CREATE TABLE IF NOT EXISTS download_verlauf (
  tag            TEXT    PRIMARY KEY,
  aktiv          INTEGER NOT NULL,
  je_gesehen     INTEGER NOT NULL,
  windows        INTEGER NOT NULL,
  linux          INTEGER NOT NULL,
  releases_aktiv INTEGER NOT NULL,
  releases_je    INTEGER NOT NULL
);

-- Seiten des Hauptfensters, je Tag zusammengezählt aus den Meldungen. Nur
-- Seiten-Kennungen aus pages.js — keine Inhalte, keine Zeitpunkte. Bewusst
-- NICHT mit `tage` verknüpft (keine Version, kein Land, kein System).

-- Aufrufe je Seite.
CREATE TABLE IF NOT EXISTS seiten (
  tag   TEXT    NOT NULL,
  seite TEXT    NOT NULL,
  n     INTEGER NOT NULL,
  PRIMARY KEY (tag, seite)
);

-- Auf welchem Weg eine Seite geöffnet wurde (Seitenleiste, Sprung, Overlay,
-- Tray-Menü, Programmstart).
CREATE TABLE IF NOT EXISTS seiten_wege (
  tag   TEXT    NOT NULL,
  seite TEXT    NOT NULL,
  weg   TEXT    NOT NULL,
  n     INTEGER NOT NULL,
  PRIMARY KEY (tag, seite, weg)
);

-- Klicks bis zur Zielseite: wie oft eine Seite nach `klicks` Klicks erreicht
-- wurde. `klicks` = 10 heißt „10 oder mehr".
CREATE TABLE IF NOT EXISTS seiten_klicks (
  tag    TEXT    NOT NULL,
  seite  TEXT    NOT NULL,
  klicks INTEGER NOT NULL,
  n      INTEGER NOT NULL,
  PRIMARY KEY (tag, seite, klicks)
);

-- Fehlgriffe: Seite `von` nach wenigen Sekunden wieder verlassen, danach
-- auf Seite `nach` geblieben.
CREATE TABLE IF NOT EXISTS seiten_fehlgriffe (
  tag  TEXT    NOT NULL,
  von  TEXT    NOT NULL,
  nach TEXT    NOT NULL,
  n    INTEGER NOT NULL,
  PRIMARY KEY (tag, von, nach)
);

-- Handlungen: wie oft eine Handlung aus ACTIONS (pages.js) genutzt wurde —
-- nur die Anzahl, keine Mengen, keine Namen.
CREATE TABLE IF NOT EXISTS seiten_handlungen (
  tag      TEXT    NOT NULL,
  handlung TEXT    NOT NULL,
  n        INTEGER NOT NULL,
  PRIMARY KEY (tag, handlung)
);

-- ------------------------------------------------------------ ab VerseKit 5.9
-- Neue Felder der Meldung (pages.js ab „ab VerseKit 5.9“). Alle Tabellen ohne
-- Kennung und bewusst NICHT mit `tage` verknüpft (keine Version, kein Land,
-- kein System). Einzige Verknüpfung: Funktion mit grober Altersgruppe (drei
-- Gruppen, die Übersicht zeigt eine Gruppe erst ab 5 Meldungen).

-- Jede Meldung einmal, mit den ganzen Tagen seit der letzten eigenen Meldung
-- (0 bis 92, 92 = so lange oder länger). -1 = Feld fehlt (Fassung vor 5.9),
-- -2 = Feld fehlt bei einer Fassung ab 5.9, also die allererste Meldung.
-- Daraus: verschiedene Nutzer in 7 und 30 Tagen.
CREATE TABLE IF NOT EXISTS meldungen_pause (
  tag   TEXT    NOT NULL,
  pause INTEGER NOT NULL,
  n     INTEGER NOT NULL,
  PRIMARY KEY (tag, pause)
);

-- Wiederkehr: je Starttag (Tag der Meldung minus Alter) und Fenster (w1 = Alter
-- 1 bis 6, w2 = Alter 7 bis 13, m2 = Alter 30 bis 59 nur von Fassungen ab 5.10.0), wie viele Meldungen die ERSTE ihrer Installation
-- im Fenster waren. Die Entscheidung fällt beim Schreiben aus Alter und Pause;
-- gespeichert wird nur dieser Zähler, kein Alter und keine Pause. Schlüssel mit
-- angehängtem x (w1x, w2x): Meldung im Fenster, aber ohne Pause (ältere Fassung),
-- also nicht zu bestimmen; mit angehängtem a (w1a, w2a): jede Meldung im Fenster.
-- Gilt erst ab dem Tag in `ablage` (Schlüssel
-- rueckkehr_ab, vom Worker beim ersten Schreiben gesetzt): davor fehlen die Zähler.
CREATE TABLE IF NOT EXISTS rueckkehr (
  start   TEXT    NOT NULL,
  fenster TEXT    NOT NULL,
  n       INTEGER NOT NULL,
  PRIMARY KEY (start, fenster)
);

-- Jede Meldung einmal, je Altersgruppe aus `alter` (neu 0 bis 6, dabei 7 bis 29,
-- treu 30 und mehr, sonst unbekannt). Grundmenge für den Anteil je Funktion.
CREATE TABLE IF NOT EXISTS meldungen_gruppe (
  tag    TEXT    NOT NULL,
  gruppe TEXT    NOT NULL,
  n      INTEGER NOT NULL,
  PRIMARY KEY (tag, gruppe)
);

-- Je Meldung +1 für jede genutzte Funktion (FEATURES in pages.js), je Gruppe.
CREATE TABLE IF NOT EXISTS funktionen_nutzer (
  tag      TEXT    NOT NULL,
  funktion TEXT    NOT NULL,
  gruppe   TEXT    NOT NULL,
  n        INTEGER NOT NULL,
  PRIMARY KEY (tag, funktion, gruppe)
);

-- Summen aus `funktionen`: wie oft etwas außerhalb der Seitenaufrufe geschah
-- (EVENTS in pages.js), nur die Anzahl.
CREATE TABLE IF NOT EXISTS ereignisse (
  tag      TEXT    NOT NULL,
  ereignis TEXT    NOT NULL,
  n        INTEGER NOT NULL,
  PRIMARY KEY (tag, ereignis)
);

-- Einrichtungsschritte (SETUP_STEPS), nur aus Meldungen von Installationen bis
-- 7 Tage alt. Die Zeile `_basis` zählt, wie viele solche Meldungen das Feld trugen.
CREATE TABLE IF NOT EXISTS einrichtung (
  tag     TEXT    NOT NULL,
  schritt TEXT    NOT NULL,
  n       INTEGER NOT NULL,
  PRIMARY KEY (tag, schritt)
);

-- Wie lange das Hauptfenster je Öffnen offen war, als Stufe (WINDOW_STEPS), summiert.
CREATE TABLE IF NOT EXISTS fenster (
  tag   TEXT    NOT NULL,
  stufe TEXT    NOT NULL,
  n     INTEGER NOT NULL,
  PRIMARY KEY (tag, stufe)
);

-- ------------------------------------------------------------ GitHub-Besucher
-- Zahlen von GitHub zum Repo (Traffic). GitHub löscht sie nach 14 Tagen; der
-- Worker holt sie einmal am Tag. Keine Personen, nur Summen von GitHub.

-- Aufrufe und Personen je Tag (UTC). Derselbe Tag wird überschrieben, nie
-- addiert: GitHub korrigiert den jüngsten Tag nach.
CREATE TABLE IF NOT EXISTS github_tage (
  tag      TEXT    PRIMARY KEY,
  aufrufe  INTEGER NOT NULL,
  personen INTEGER NOT NULL
);

-- Quellen (`art` = quelle) und meistbesuchte Seiten (`art` = seite), wie GitHub
-- sie am Abruftag `tag` nennt: jeweils die Summe der 14 Tage davor. Zeilen
-- verschiedener Abruftage überlappen und dürfen nie addiert werden.
CREATE TABLE IF NOT EXISTS github_herkunft (
  tag      TEXT    NOT NULL,
  art      TEXT    NOT NULL,
  name     TEXT    NOT NULL,
  aufrufe  INTEGER NOT NULL,
  personen INTEGER NOT NULL,
  PRIMARY KEY (tag, art, name)
);
