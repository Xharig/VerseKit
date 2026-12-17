// SPDX-License-Identifier: GPL-3.0-only
//
// Die Seiten des VerseKit-Hauptfensters: Kennung → Gruppe und Name, in der
// Reihenfolge der Seitenleiste. Der Worker nimmt in den Seitenzählern nur
// diese Kennungen an; die Übersicht zeigt sie mit diesen Namen, auch mit 0.
//
// ⚠ Muss zu den gezählten Seiten in `crates/versekit-core/src/usage.rs`
// passen — der Selbsttest vergleicht beides.

export const PAGES = {
  uebersicht: ['Start', 'Übersicht'],
  liste: ['Baupläne', 'Bauplan-Katalog'],
  fortschritt: ['Baupläne', 'Bauplan-Fortschritt'],
  auftragslog: ['Baupläne', 'Aufträge & Protokoll'],
  // Die Kennung `erkennung` zählt alle Fassungen zusammen.
  erkennung: ['Baupläne', 'Bauplan-Erkennung'],
  auftragsfinder: ['Baupläne', 'Auftragsfinder'],
  hangar: ['Flotte & Logistik', 'Mein Hangar'],
  wunschliste: ['Flotte & Logistik', 'Wunschliste'],
  asop: ['Flotte & Logistik', 'Schiffe benennen'],
  meinlager: ['Flotte & Logistik', 'Mein Lager'],
  staffellager: ['Flotte & Logistik', 'Lager der Einheit'],
  orgalager: ['Flotte & Logistik', 'Orga-Lager'],
  // Alte Seitennamen, die ältere Fassungen melden (siehe MERGED).
  lager: ['Flotte & Logistik', 'Rohstofflager'],
  handelslager: ['Flotte & Logistik', 'Handelslager'],
  herstellung: ['Herstellung', 'Herstellung'],
  farmliste: ['Herstellung', 'Was ich farmen muss'],
  bergbau: ['Abbau & Bergung', 'Bergbau'],
  raffinerien: ['Abbau & Bergung', 'Raffinerien'],
  bergung: ['Abbau & Bergung', 'Was steckt drin?'],
  zerlegen: ['Abbau & Bergung', 'Lohnt das Zerlegen?'],
  laeden: ['Handel', 'Shops'],
  // Seit Dezember 2026 eine Seite „Handel“ mit zwei Reitern; jeder zählt weiter unter seiner alten Kennung.
  verkauf: ['Handel', 'Handel · Waren (Kaufen & Verkaufen)'],
  routen: ['Handel', 'Handel · Fahrten (Routen)'],
  bedarf: ['Beschaffung', 'Bedarf der Einheit'],
  orgaauftraege: ['Beschaffung', 'Orga-Aufträge'],
  einkaufsliste: ['Beschaffung', 'Einkaufsliste'],
  notizen: ['Beschaffung', 'Notizen'],
  contested: ['Beschaffung', 'Contested Zones'],
  statistik_auswertung: ['Statistik', 'Auswertung'],
  // Seit Dezember 2026 eine Seite „Statistik“ mit Reitern; jeder zählt weiter unter seiner alten Kennung.
  statistik: ['Statistik', 'Statistik · Übersicht'],
  statistik_schiffe: ['Statistik', 'Statistik · Schiffe & Ausrüstung'],
  statistik_auftraege: ['Statistik', 'Statistik · Aufträge'],
  statistik_quantum: ['Statistik', 'Statistik · Quantenreisen'],
  statistik_stabil: ['Statistik', 'Statistik · Stabilität'],
  allgemein: ['Einstellungen', 'Allgemein'],
  anzeige: ['Einstellungen', 'Overlay'],
  darstellung: ['Einstellungen', 'Darstellung'],
  ordner: ['Einstellungen', 'Installation & Pfade'],
  module: ['Einstellungen', 'Module'],
  startprogramme: ['Einstellungen', 'Startprogramme'],
  basetool: ['Einstellungen', 'Verbindung & Abgleich'],
  orgaverbinden: ['Einstellungen', 'Orga verbinden'],
  bestand: ['Einstellungen', 'Sichern & Zurücksetzen'],
  spiel: ['Spiel-Einstellungen', 'Spiel'],
  uebersetzung: ['Spiel-Einstellungen', 'Übersetzung'],
  grafik: ['Spiel-Einstellungen', 'Grafik'],
  blickwinkel: ['Spiel-Einstellungen', 'FOV'],
  joysticks: ['Spiel-Einstellungen', 'Steuerung'],
  achsen: ['Spiel-Einstellungen', 'Achsen & Kurven'],
  shader: ['Spiel-Einstellungen', 'Shader-Cache'],
  wasistneu: ['Info', 'Was ist neu'],
  patchaenderungen: ['Info', 'Geänderte Spielwerte'],
  ueber: ['Info', 'Update & Über'],
  serverstatus: ['Info', 'Serverstatus'],
  handlesuche: ['Info', 'Handle-Suche'],
  diagnose: ['Info', 'Fehler melden'],
  danke: ['Info', 'Danke & Lizenzen'],
  // Bereichsseiten der Kartenansicht (`cards.area_page_id`).
  bereich_bauplaene: ['Karten', 'Bereich Baupläne'],
  bereich_logistik: ['Karten', 'Bereich Flotte & Logistik'],
  bereich_schiffe: ['Karten', 'Bereich Schiffe'],
  bereich_werkstatt: ['Karten', 'Bereich Herstellung'],
  bereich_bergung: ['Karten', 'Bereich Abbau & Bergung'],
  bereich_handel: ['Karten', 'Bereich Handel'],
  bereich_beschaffung: ['Karten', 'Bereich Beschaffung'],
  bereich_statistiken: ['Karten', 'Bereich Statistik'],
  bereich_einstellungen: ['Karten', 'Bereich Einstellungen'],
  bereich_spiel_einst: ['Karten', 'Bereich Spiel-Einstellungen'],
  bereich_basetool: ['Karten', 'Bereich Basetool'],
  bereich_info: ['Karten', 'Bereich Info'],
  // Neue Seiten von VerseKit 5.
  signatur: ['Abbau & Bergung', 'Signaturen'],
  finanzen: ['Handel', 'Finanzen'],
  bank: ['Handel', 'Bank'],
  statistik_flugbuch: ['Statistik', 'Statistik · Flugbuch'],
  streamdeck: ['Einstellungen', 'Tasten & Stream Deck'],
  wikelo: ['Beschaffung', 'Wikelo'],
};

// Seiten ohne eigenen Reiter: Der Worker nimmt sie weiter an (ältere
// Fassungen melden sie), die Übersicht zählt sie bei der genannten Seite mit
// und zeigt sie nicht als eigene Zeile.
export const MERGED = {
  asop: 'hangar',
  lager: 'meinlager',
  handelslager: 'meinlager',
  bereich_schiffe: 'bereich_logistik',
  // Seit 5.1.4 die letzte Karte der Seite Grafik.
  shader: 'grafik',
};

// Die Wege, auf denen eine Seite geöffnet wird (`page_usage.ROUTES`).
export const ROUTES = {
  seitenleiste: 'Seitenleiste',
  sprung: 'Sprung im Fenster',
  overlay: 'Overlay',
  tray: 'Tray-Menü',
  start: 'Programmstart',
  karte: 'Karte',
  pfad: 'Pfadzeile',
};

// Die Handlungen, die das Programm zählt (`page_usage.ACTIONS`) — nur wie
// oft, nie womit. Andere Kennungen lehnt der Worker ab.
export const ACTIONS = {
  lager_hand: 'Mein Lager: Rohstoff von Hand eingetragen',
  lager_raffinerie: 'Mein Lager: Raffinerie-Ausbeute eingetragen',
  lager_scan: 'Mein Lager: Bildschirm gelesen',
  lager_sync: 'Mein Lager: Jetzt übertragen',
  abgleich_karte: 'Basetool: Karte „Jetzt abgleichen"',
  karte_raffinerie: 'Karte: Raffinerie-Scanner',
  karte_scanner: 'Karte: Mining-Scanner an/aus',
  karte_tr_pruefen: 'Karte: Übersetzung prüfen',
  karte_tr_neu: 'Karte: Übersetzung neu einlesen',
  galerie_offen: 'Galerie „Was ist neu" geöffnet',
  galerie_sprung: 'Galerie: zur Seite gesprungen',
  galerie_karten: 'Galerie: Kartenansicht ausprobiert',
};

// Die Kacheln der Startseite (`overview.TILES`) — für das Merkmal der
// ausgeblendeten Kacheln. Andere Kennungen lehnt der Worker ab.
export const TILES = {
  spiel: 'Spiel', standort: 'Standort', besucht: 'In dieser Sitzung besucht',bauplaene: 'Baupläne',
  uebersetzung: 'Übersetzung', spielzeit: 'Spielzeit', rechner: 'Rechner',
  dienste: 'Dienste', raffinerie: 'Raffinerie', lager: 'Lager',
  auftraege: 'Aufträge', neu_patch: 'Neu im Patch', merkliste: 'Merkliste',
  bedarf: 'Bedarf der Einheit', funde: 'Letzte Funde', sicherung: 'Sicherung',
  notizen: 'Notizen', executive_hangar: 'Executive Hangar',
};

// Neu mit VerseKit 5: die Suche. Stehen bewusst NICHT in ROUTES und ACTIONS
// oben, denn deren Listen vergleicht der Selbsttest der Python-Fassung 1:1 mit
// `page_usage.py`. Der Worker nimmt beide Listen an, die Übersicht zeigt beide.
//   suche (Weg)          eine Seite wurde über das Suchfeld oder den Menüfilter geöffnet
//   suche_benutzt        wie oft gesucht wurde (nur die Anzahl, nie das Suchwort)
//   suche_ohne_treffer   wie oft die Suche nichts fand (nur die Anzahl)
export const ROUTES_V5 = { suche: 'Suche' };
export const SEARCH = {
  suche_benutzt: 'Suche benutzt',
  suche_ohne_treffer: 'Suche ohne Treffer',
};

// Die Stufe MAX_CLICKS steht für so viele Klicks und mehr (`page_usage.MAX_CLICKS`).
export const MAX_CLICKS = 10;
export const MAX_COUNT = 9999;
export const MAX_MISS_PAIRS = 20;

// ------------------------------------------------------------ ab VerseKit 5.9
//
// Neue Felder der Meldung. Jede Liste hier muss zu `crates/versekit-core/src/usage.rs`
// passen (Gleichheitsprüfung in `crates/versekit-parity/src/usage.rs`). Ältere
// Fassungen schicken die Felder nicht; der Worker nimmt Meldungen mit und ohne an.

// `pause`: ganze Tage seit der letzten eigenen Meldung, die angekommen ist, 0 bis
// MAX_PAUSE (MAX_PAUSE heißt „so lange oder länger“). Fehlt bei der allerersten
// Meldung einer Installation. Daraus: verschiedene Nutzer in 7, 30 und 90 Tagen
// ohne Kennung (eine Meldung ist die erste im Zeitraum, wenn ihre Pause länger
// ist als die Tage seit Zeitraumbeginn) und Rückkehrer.
export const MAX_PAUSE = 92;

// Wiederkehr: die Fenster, in denen eine Installation nach dem Start wieder
// gemeldet haben kann, als Alter in Tagen von bis. Fassungen vor 5.10.0 melden das
// Alter nur bis 31 (31 = „31 oder älter“), ab 5.10.0 bis 60 (60 = „60 oder älter“).
// Das Fenster m2 (Monat 2, Tag 30 bis 59) zählt darum nur Meldungen ab 5.10.0.
export const RETURN_WINDOWS = { w1: [1, 6], w2: [7, 13], m2: [30, 59] };
// Ab dieser Fassung meldet das Programm das Alter bis 60.
export const AGE60_SINCE = [5, 10, 0];

// Zu welchen Fenstern diese Meldung zählt (Schlüssel für `rueckkehr`). Eine
// Meldung mit Alter k und Pause p war die erste im Fenster ab `lo`, wenn die
// Meldung davor (Alter k - p) vor dem Fenster lag; die allererste Meldung
// überhaupt (PAUSE_FIRST = -2) zählt als erste. Fehlt die Pause (ältere Fassung,
// -1), zählt sie unter dem Schlüssel mit angehängtem x: „im Fenster, aber nicht
// zu bestimmen“. Jede Meldung im Fenster zählt zusätzlich unter dem Schlüssel
// mit angehängtem a; x durch a sagt der Übersicht, wie vollständig ein Fenster ist.
export function returnKeys(alter, pause, modern) {
  const out = [];
  for (const [key, [lo, hi]] of Object.entries(RETURN_WINDOWS)) {
    if (alter < lo || alter > hi) continue;
    if (key === 'm2' && !modern) continue;
    out.push(key + 'a');
    if (pause === -1) out.push(key + 'x');
    else if (pause === -2 || alter - pause < lo) out.push(key);
  }
  return out;
}

// `funktionen`: wie oft etwas außerhalb der Seitenaufrufe geschah, seit der
// letzten Meldung, je Kennung 1 bis MAX_COUNT. Nur die Anzahl, nie Inhalte.
export const EVENTS = {
  overlay_gezeigt: 'Overlay im Spiel eingeblendet',
  streamdeck_taste: 'Stream-Deck-Taste gedrückt',
  bauplan_erkannt: 'Bauplan im Spiel erkannt',
  auftrag_erkannt: 'Auftrag im Spiel erkannt',
  signatur_gelesen: 'Signatur gelesen',
  raffinerie_gelesen: 'Raffinerie-Bildschirm gelesen',
  uebersetzung_installiert: 'Übersetzung installiert oder aktualisiert',
};

// `einrichtung`: welche Schritte des Anfangs eine Installation schon geschafft
// hat, als Liste von Kennungen (Zustand, keine Anzahl). Der Worker wertet sie nur
// bei Installationen bis MAX_SETUP_AGE Tage aus: „Wo brechen Neue ab?“.
export const SETUP_STEPS = {
  spielordner: 'Spielordner gefunden',
  spiel_gelesen: 'Spiel einmal mitgelesen (Game.log)',
  erste_erkennung: 'Erstes Ereignis erkannt (Bauplan, Auftrag, Ort …)',
};
export const MAX_SETUP_AGE = 7;

// `fenster`: wie lange das Hauptfenster je Öffnen offen war, als Stufen mit
// Anzahl. Nur Stufen, nie Zeitpunkte.
export const WINDOW_STEPS = {
  unter_1: 'unter 1 Minute',
  '1_5': '1 bis 5 Minuten',
  '5_15': '5 bis 15 Minuten',
  '15_60': '15 bis 60 Minuten',
  ueber_60: 'über 60 Minuten',
};

// Altersgruppen für „Was nutzen die, die bleiben?“ (aus `alter`).
// Fehlt `alter`, zählt die Meldung unter `unbekannt`.
// `treu` reicht bis 60, dem höchsten Alter, das das Programm meldet („60 oder älter“;
// Fassungen vor 5.10.0 melden bis 31).
export const AGE_GROUPS = { neu: [0, 6], dabei: [7, 29], treu: [30, 60] };

// Die Funktionen, nach denen die Übersicht fragt: „Welche Funktionen tragen?“.
// Eine Meldung nutzt eine Funktion, wenn eine ihrer Seiten auf einem anderen Weg
// als `start` geöffnet wurde (die Seite, mit der das Fenster aufgeht, ist keine
// Nutzung), oder eine ihrer Handlungen oder Ereignisse vorkommt. Einstellungen,
// Info- und Bereichsseiten sind keine Funktion.
export const FEATURES = {
  bauplaene: { name: 'Baupläne und Aufträge', seiten: ['liste', 'fortschritt', 'auftragslog', 'erkennung', 'auftragsfinder'],
    handlungen: [], ereignisse: ['bauplan_erkannt', 'auftrag_erkannt'] },
  overlay: { name: 'Overlay im Spiel', seiten: [], handlungen: [], ereignisse: ['overlay_gezeigt'] },
  hangar: { name: 'Hangar und Wunschliste', seiten: ['hangar', 'wunschliste', 'asop'], handlungen: [], ereignisse: [] },
  lager: { name: 'Lager', seiten: ['meinlager', 'staffellager', 'orgalager', 'lager', 'handelslager'],
    handlungen: ['lager_hand', 'lager_raffinerie', 'lager_scan', 'lager_sync'], ereignisse: [] },
  herstellung: { name: 'Herstellung', seiten: ['herstellung', 'farmliste'], handlungen: [], ereignisse: [] },
  bergbau: { name: 'Bergbau und Signaturen', seiten: ['bergbau', 'raffinerien', 'signatur'],
    handlungen: ['karte_raffinerie', 'karte_scanner'], ereignisse: ['signatur_gelesen', 'raffinerie_gelesen'] },
  bergung: { name: 'Bergung und Zerlegen', seiten: ['bergung', 'zerlegen'], handlungen: [], ereignisse: [] },
  handel: { name: 'Handel und Finanzen', seiten: ['laeden', 'verkauf', 'routen', 'finanzen', 'bank'], handlungen: [], ereignisse: [] },
  beschaffung: { name: 'Beschaffung', seiten: ['bedarf', 'wikelo', 'orgaauftraege', 'einkaufsliste', 'notizen', 'contested'],
    handlungen: [], ereignisse: [] },
  statistik: { name: 'Statistik und Flugbuch', seiten: ['statistik', 'statistik_auswertung', 'statistik_schiffe',
    'statistik_auftraege', 'statistik_quantum', 'statistik_stabil', 'statistik_flugbuch'], handlungen: [], ereignisse: [] },
  spieleinstellungen: { name: 'Spiel-Einstellungen', seiten: ['spiel', 'grafik', 'blickwinkel', 'joysticks', 'achsen', 'shader'],
    handlungen: [], ereignisse: [] },
  uebersetzung: { name: 'Übersetzung', seiten: ['uebersetzung'], handlungen: ['karte_tr_pruefen', 'karte_tr_neu'],
    ereignisse: ['uebersetzung_installiert'] },
  streamdeck: { name: 'Stream Deck', seiten: ['streamdeck'], handlungen: [], ereignisse: ['streamdeck_taste'] },
  werkzeuge: { name: 'Handle-Suche, Serverstatus, Patchwerte', seiten: ['handlesuche', 'serverstatus', 'patchaenderungen'],
    handlungen: [], ereignisse: [] },
};
