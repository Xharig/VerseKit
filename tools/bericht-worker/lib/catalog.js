// SPDX-License-Identifier: GPL-3.0-only
//
// The fixed lists of the report page. The program sends only these keys; labels and headings are written here,
// never taken from the sender. `crates/versekit-core/src/report_public.rs` holds the same keys, a test there
// compares the two.

/** kind -> [label on GitHub, word in German, word in English] */
export const KINDS = {
  fehler: ['fehler', 'Fehler', 'Bug'],
  daten: ['falsche daten', 'Falsche Daten', 'Wrong data'],
  wunsch: ['wunsch', 'Wunsch', 'Wish'],
  frage: ['frage', 'Frage', 'Question'],
  uebersetzung: ['übersetzung', 'Übersetzung', 'Translation'],
  absturz: ['absturz', 'Absturz', 'Crash'],
};

/** area -> [German, English]: the pages of the sidebar under their names there, then two of their own. */
export const AREAS = {
  uebersicht: ['Übersicht', 'Overview'],
  notizen: ['Notizen', 'Notes'],
  bauplaene: ['Bauplan-Katalog', 'Blueprint catalogue'],
  herstellung: ['Herstellung', 'Crafting'],
  bergbau: ['Bergbau', 'Mining'],
  bergung: ['Zerlegen & Bergen', 'Dismantle & Salvage'],
  shops: ['Shops', 'Shops'],
  handel: ['Handel', 'Trade'],
  finanzen: ['Finanzen', 'Finances'],
  bank: ['Kartellbank', 'Cartel Bank'],
  hangar: ['Mein Hangar', 'My hangar'],
  lager: ['Mein Lager', 'My Inventory'],
  einheitslager: ['Lager der Einheit', 'Unit storage'],
  orgalager: ['Orga-Lager', 'Org stock'],
  auftragsfinder: ['Auftragsfinder', 'Contract finder'],
  auftragsprotokoll: ['Auftragsprotokoll', 'Contract log'],
  wikelo: ['Wikelo', 'Wikelo'],
  auftraege: ['Aufträge (Basetool)', 'Job orders (Basetool)'],
  orgaauftraege: ['Orga-Aufträge', 'Org orders'],
  bedarf: ['Bedarf der Einheit', 'Unit demand'],
  einkaufsliste: ['Einkaufsliste', 'Shopping list'],
  contested: ['Contested Zones', 'Contested Zones'],
  statistik: ['Statistik', 'Statistics'],
  allgemein: ['Allgemein', 'General'],
  toene: ['Töne & Warnungen', 'Sounds & warnings'],
  overlay: ['Overlay', 'Overlay'],
  streamdeck: ['Tasten & Stream Deck', 'Keys & Stream Deck'],
  spieldaten: ['Spiel & Daten', 'Game & data'],
  verbindungen: ['Verbindungen', 'Connections'],
  spiel: ['Spiel', 'Game'],
  uebersetzung: ['Übersetzung', 'Translation'],
  grafik: ['Grafik', 'Graphics'],
  blickwinkel: ['FOV', 'Field of view'],
  steuerung: ['Steuerung', 'Controls'],
  achsen: ['Achsen & Kurven', 'Axes & curves'],
  ueber: ['Update & Über', 'Update & About'],
  patchaenderungen: ['Geänderte Spielwerte', 'Changed game values'],
  serverstatus: ['Serverstatus', 'Server status'],
  handlesuche: ['Handle-Suche', 'Handle search'],
  danke: ['Danke & Lizenzen', 'Thanks & Licenses'],
  installation: ['Installation und Update', 'Installation and update'],
  unbekannt: ['Weiß ich nicht', 'I do not know'],
};

/** how often -> [German, English] */
export const OFTEN = {
  immer: ['jedes Mal', 'every time'],
  manchmal: ['manchmal', 'sometimes'],
  einmal: ['einmal', 'once'],
};

export const FROM_PROGRAM = 'aus dem Programm';
