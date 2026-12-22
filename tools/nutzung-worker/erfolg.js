// SPDX-License-Identifier: GPL-3.0-only
//
// Die Rechnungen hinter der Übersicht: je Kennzahl der gewählte Zeitraum gegen
// den gleich langen Vorzeitraum. Reine Funktionen ohne Seite und ohne
// Datenbank, damit worker.test.mjs sie direkt prüfen kann. client.js setzt
// denselben Quelltext (`Function.prototype.toString`) ins Skript der Seite.
// ⚠ Darum gilt hier dieselbe Regel wie in client.js: kein Gravis, kein Dollar
// mit geschweifter Klammer, kein Rückwärtsschrägstrich (Prüfung im Test).
// Darum auch keine regulären Ausdrücke mit Rückwärtsschrägstrich.
//
// Ein Zeitraum ist eine Liste von Tagen (UTC-Daten als Text, JJJJ-MM-TT),
// älteste zuerst. Die festen Zeiträume enden gestern: der laufende Tag zählt
// nie mit, weil er noch nicht zu Ende ist.

// Der Tag `n` Tage vor `day` (negativ: danach).
export function dayBefore(day, n) {
  return new Date(Date.parse(day + 'T00:00:00Z') - n * 86400000).toISOString().slice(0, 10);
}

// Alle Tage von `from` bis `to`, beide eingeschlossen.
export function spanDays(from, to) {
  const out = [];
  for (let t = from; t <= to; t = dayBefore(t, -1)) out.push(t);
  return out;
}

// Die `n` vollen Tage bis gestern.
export function lastDays(today, n) {
  return spanDays(dayBefore(today, n), dayBefore(today, 1));
}

// Der gleich lange Zeitraum direkt davor.
export function prevSpan(days) {
  return spanDays(dayBefore(days[0], days.length), dayBefore(days[0], 1));
}

// Die 7 vollen Tage der Woche `back` (0 = diese, 1 = Vorwoche, …), älteste zuerst.
export function weekDays(today, back) {
  const out = [];
  for (let i = 7; i >= 1; i--) out.push(dayBefore(today, i + 7 * back));
  return out;
}

// Montag der Woche (UTC), in der `day` liegt.
export function monday(day) {
  return dayBefore(day, (new Date(day + 'T00:00:00Z').getUTCDay() + 6) % 7);
}

// Veränderung von `before` zu `now`. mode 'prozent': relativ in Prozent,
// mode 'punkte': Unterschied zweier Anteile in Prozentpunkten.
// Gibt { art: 'auf' | 'ab' | 'gleich' | 'neu' | 'keiner', pfeil, text } zurück;
// der Pfeil steht immer auch als Zeichen da, nie nur als Farbe.
// `from` (optional) ist der Tag als Text („21.12.“), ab dem der Vergleich geht (compareFrom);
// ohne ihn heißt es nur, dass davor noch nicht gezählt wurde.
export function trend(now, before, mode, from) {
  if (now === null || now === undefined) return { art: 'keiner', pfeil: '', text: 'noch kein Vergleich' };
  if (before === null || before === undefined) {
    return { art: 'keiner', pfeil: '', text: from ? 'Vergleich ab ' + from : 'davor noch nicht gezählt' };
  }
  if (mode === 'punkte') {
    const d = Math.round((now - before) * 100);
    if (d === 0) return { art: 'gleich', pfeil: '=', text: 'gleich wie im Vorzeitraum' };
    return { art: d > 0 ? 'auf' : 'ab', pfeil: d > 0 ? '▲' : '▼',
             text: (d > 0 ? '+' : '−') + Math.abs(d) + ' Punkte zum Vorzeitraum' };
  }
  if (before === 0) {
    if (now === 0) return { art: 'gleich', pfeil: '=', text: 'gleich wie im Vorzeitraum' };
    return { art: 'neu', pfeil: '▲', text: 'neu, im Vorzeitraum 0' };
  }
  const p = Math.round(((now - before) / before) * 100);
  if (p === 0) return { art: 'gleich', pfeil: '=', text: 'gleich wie im Vorzeitraum' };
  return { art: p > 0 ? 'auf' : 'ab', pfeil: p > 0 ? '▲' : '▼',
           text: (p > 0 ? '+' : '−') + Math.abs(p) + ' % zum Vorzeitraum' };
}

// a) Aktive Installationen je Tag: Schnitt im Zeitraum gegen den Vorzeitraum.
// `sums` = [{ tag, n }]. Vor der ersten Meldung überhaupt gibt es keinen Wert
// (null), sonst würde der Start als Wachstum aus 0 gelten.
export function activeSpan(sums, days, prev) {
  const per = {};
  let first = null;
  for (const r of sums) {
    per[r.tag] = (per[r.tag] || 0) + r.n;
    if (r.n > 0 && (first === null || r.tag < first)) first = r.tag;
  }
  const avg = (list) => list.reduce((a, t) => a + (per[t] || 0), 0) / list.length;
  if (first === null || first > days[days.length - 1]) return { jetzt: null, vorher: null };
  return { jetzt: avg(days), vorher: first <= prev[0] ? avg(prev) : null };
}

// Erster Tag mit mindestens einer Meldung (`sums` = [{ tag, n }]), oder null.
export function firstActive(sums) {
  let first = null;
  for (const r of sums) if (r.n > 0 && (first === null || r.tag < first)) first = r.tag;
  return first;
}

// Der Tag, an dem man auf der Seite den Vergleich zum ersten Mal sieht: Der Zeitraum von `n` Tagen
// endet gestern, sein Vorzeitraum beginnt heute − 2n und muss ganz ab dem Zählbeginn `first` liegen,
// also heute = first + 2n. Ohne Zählbeginn null.
export function compareFrom(first, n) {
  return first === null || first === undefined ? null : dayBefore(first, -(2 * n));
}

// Erster Tag, an dem überhaupt ein Alter gemeldet wurde (ab VerseKit 5.2), oder null.
export function firstAge(ages) {
  let first = null;
  for (const r of ages) if (first === null || r.tag < first) first = r.tag;
  return first;
}

// b) Neue Installationen (Alter 0) im Zeitraum gegen den Vorzeitraum. Ohne jede
// Alters-Meldung null. Ein Zeitraum zählt erst, wenn er ganz in der Zeit mit
// Alters-Meldungen liegt, sonst wäre sein erster Teil fälschlich 0.
export function newSpan(ages, days, prev) {
  const first = firstAge(ages);
  if (first === null) return { jetzt: null, vorher: null };
  const sum = (list) => { const set = new Set(list);
    return ages.reduce((a, r) => a + (r.tage === 0 && set.has(r.tag) ? r.n : 0), 0); };
  return { jetzt: first <= days[0] ? sum(days) : null, vorher: first <= prev[0] ? sum(prev) : null };
}

// b2) Solange der Zeitraum noch nicht ganz in der Zeit mit Alters-Meldungen
// liegt: die Neuen vom ersten Meldetag bis gestern, dazu der erste Meldetag.
export function newSince(ages, today) {
  const first = firstAge(ages);
  if (first === null) return null;
  const n = ages.reduce((a, r) => a + (r.tage === 0 && r.tag >= first && r.tag < today ? r.n : 0), 0);
  return { n, seit: first };
}

// d) Downloads im Zeitraum aus dem Mitschreiben (`verlauf` = [{ tag, je_gesehen }],
// je_gesehen sinkt nie): Stand am Ende des letzten Tags gegen den am Ende des
// Tags vor dem Zeitraum. Fehlt eine Messung davor, gibt es keine Zahl.
export function downloadsSpan(verlauf, days, prev) {
  const rows = verlauf.slice().sort((a, b) => (a.tag < b.tag ? -1 : a.tag > b.tag ? 1 : 0));
  const standAt = (day) => { let v = null; for (const r of rows) if (r.tag <= day) v = r.je_gesehen; return v; };
  const end0 = standAt(days[days.length - 1]), end1 = standAt(dayBefore(days[0], 1)), end2 = standAt(dayBefore(prev[0], 1));
  return {
    jetzt: end0 !== null && end1 !== null ? Math.max(0, end0 - end1) : null,
    vorher: end1 !== null && end2 !== null ? Math.max(0, end1 - end2) : null,
  };
}

// Summe von `n` über die Tage einer Liste (`rows` = [{ tag, n }]).
export function sumDays(rows, days) {
  const set = new Set(days);
  let n = 0;
  for (const r of rows) if (set.has(r.tag)) n += r.n;
  return n;
}

// Ab welcher Stelle eine Tagesreihe Daten hat: Index des ersten Tags mit einem
// Wert über 0 (0, wenn es keinen gibt). Davor liegt nur die Zeit vor dem Zählen.
export function firstData(values) {
  const i = values.findIndex((v) => v > 0);
  return i < 0 ? 0 : i;
}

// Stärkster Kanal im Zeitraum (`kanaele` = [{ tag, kanal, n }]) als
// { kanal, n, gesamt } oder null, wenn kein Download ein Kennzeichen trug.
// Bei Gleichstand der alphabetisch erste, damit die Anzeige nicht springt.
export function topChannel(kanaele, days) {
  const set = new Set(days);
  // Ohne Prototyp: ein Kanal namens „constructor" (gültig, nur Kleinbuchstaben) darf nicht
  // auf die Eigenschaften eines normalen Objekts treffen.
  const m = Object.create(null);
  let total = 0;
  for (const r of kanaele) if (set.has(r.tag)) { m[r.kanal] = (m[r.kanal] || 0) + r.n; total += r.n; }
  const best = Object.keys(m).sort().reduce((a, k) => (a === null || m[k] > m[a] ? k : a), null);
  return best === null ? null : { kanal: best, n: m[best], gesamt: total };
}

// Herkunft im Zeitraum: je Kanal die Downloads (`kanaele` = downloads_kanal)
// und die Besuche der Webseite (`besuche`), beides [{ tag, kanal, n }], nur
// die Tage aus `days`. `kurzlinks` = [{ tag, n }] sind ALLE Downloads über die
// Kurzlinks; was davon kein Kennzeichen trug, steht als eigene Zeile
// `{ kanal: null, downloads, besuche: null }` (Besuche ohne Kennzeichen
// werden nicht gezählt). Absteigend nach Downloads, dann Besuchen, dann Name;
// leer, wenn es im Zeitraum weder Downloads noch Besuche gab.
export function channelList(kanaele, besuche, kurzlinks, days) {
  const set = new Set(days);
  const m = Object.create(null);
  const row = (k) => (m[k] = m[k] || { kanal: k, downloads: 0, besuche: 0 });
  let tagged = 0, all = 0;
  for (const r of kanaele) if (set.has(r.tag)) { row(r.kanal).downloads += r.n; tagged += r.n; }
  for (const r of besuche) if (set.has(r.tag)) row(r.kanal).besuche += r.n;
  for (const r of kurzlinks) if (set.has(r.tag)) all += r.n;
  const rows = Object.keys(m).map((k) => m[k]);
  if (!rows.length && !all) return [];
  rows.push({ kanal: null, downloads: Math.max(0, all - tagged), besuche: null });
  const name = (r) => (r.kanal === null ? '' : r.kanal);
  return rows.sort((a, b) => (b.downloads - a.downloads) || ((b.besuche || 0) - (a.besuche || 0))
    || (a.kanal === null ? 1 : b.kanal === null ? -1 : name(a) < name(b) ? -1 : name(a) > name(b) ? 1 : 0));
}

// Aktive Nutzer je Woche (Montag bis Sonntag, UTC): Schnitt der vollen Tage
// jeder Woche, ab dem ersten Tag mit Meldungen und ohne den laufenden Tag.
// Gibt [{ ab, schnitt, tage }] zurück, `ab` = Montag der Woche.
export function weeklyActive(sums, today) {
  const per = {};
  let first = null;
  for (const r of sums) {
    per[r.tag] = (per[r.tag] || 0) + r.n;
    if (r.n > 0 && (first === null || r.tag < first)) first = r.tag;
  }
  const last = dayBefore(today, 1);
  if (first === null || first > last) return [];
  const out = [];
  for (let start = monday(first); start <= last; start = dayBefore(start, -7)) {
    let sum = 0, n = 0;
    for (let i = 0; i < 7; i++) {
      const t = dayBefore(start, -i);
      if (t < first || t > last) continue;
      sum += per[t] || 0; n += 1;
    }
    out.push({ ab: start, schnitt: n ? sum / n : 0, tage: n });
  }
  return out;
}

// Fertige Versionen mit Datum für die Markierungen in den Kurven, aus den
// GitHub-Zahlen und dem Mitschreiben (gelöschte eingeschlossen), jede Version
// einmal, älteste zuerst, am selben Tag nach Version. Vorabversionen (-rc)
// zählen nicht.
export function releaseMarks(downloads, bestand) {
  const seen = {};
  for (const r of downloads) if (!r.vorab && r.am) seen[r.tag] = String(r.am).slice(0, 10);
  for (const b of bestand) {
    if (b.vorab || seen[b.version]) continue;
    const am = b.veroeffentlicht || '';
    if (am) seen[b.version] = String(am).slice(0, 10);
  }
  return Object.keys(seen).map((tag) => ({ tag, am: seen[tag] }))
    .sort((a, b) => (a.am < b.am ? -1 : a.am > b.am ? 1 : cmpVersion(a.tag, b.tag)));
}

// Versionen vergleichen ('v5.9.0', '5.10.1-rc2'): negativ, 0 oder positiv.
// Eine fertige Version ist neuer als ihre Vorabversionen.
export function cmpVersion(a, b) {
  const part = (v) => { let s = String(v); if (s.charAt(0) === 'v') s = s.slice(1);
    const [core, pre] = s.split('-'); return [core.split('.').map(Number), pre ? Number(pre.slice(2)) || 0 : null]; };
  const [na, pa] = part(a), [nb, pb] = part(b);
  for (let i = 0; i < 3; i++) { const d = (na[i] || 0) - (nb[i] || 0); if (d) return d; }
  if (pa === null || pb === null) return (pa === null ? 1 : 0) - (pb === null ? 1 : 0);
  return pa - pb;
}

// e) Verschiedene Nutzer im Zeitraum aus der Pause (`meldungen_pause` =
// [{ tag, pause, n }]): eine Meldung ist die erste ihrer Installation im
// Zeitraum, wenn ihre Pause länger ist als die Tage seit Zeitraumbeginn, oder
// wenn sie die allererste Meldung überhaupt ist (pause -2). Pause -1 = ältere
// Fassung ohne das Feld, zählt nicht. Gibt { nutzer, mit, alle } zurück: mit =
// Meldungen, die das Feld tragen (Fassung ab 5.9), alle = alle Meldungen.
export function distinctUsers(pauses, days) {
  const index = {};
  days.forEach((t, i) => { index[t] = i; });
  let nutzer = 0, mit = 0, alle = 0;
  for (const r of pauses) {
    if (!(r.tag in index)) continue;
    alle += r.n;
    if (r.pause === -1) continue;
    mit += r.n;
    if (r.pause === -2 || r.pause > index[r.tag]) nutzer += r.n;
  }
  return { nutzer, mit, alle };
}

// e2) Erster Tag, an dem Meldungen das Feld `pause` trugen (Fassungen ab 5.8.2,
// Pause nicht -1), oder null. Davor kann niemand als „erste Meldung im Fenster“
// erkannt werden: die Zählung beginnt frühestens an diesem Tag.
export function pauseStart(pauses) {
  let first = null;
  for (const r of pauses) if (r.pause !== -1 && r.n > 0 && (first === null || r.tag < first)) first = r.tag;
  return first;
}

// e3) Verschiedene Nutzer in den letzten `n` vollen Tagen, aber nur ab dem
// ersten Tag mit Pause-Daten. Ein Fenster, das weiter zurückreicht, wird dort
// abgeschnitten (sonst zählt nur, wer länger als das ganze Fenster fehlte).
// Gibt { nutzer, mit, alle, ab, tage, voll, vollAb } zurück: ab = erster
// gezählter Tag (null ohne Daten), tage = gezählte Tage, voll = alle `n` Tage
// abgedeckt, vollAb = ab welchem heutigen Tag das Fenster voll ist, ohne = Anteil
// der Meldungen ohne das Feld, schnitt = Meldungen je Tag, bereit = die Zahl darf
// gezeigt werden (Fenster voll und höchstens 5 % ohne Feld). Wer in der Mitte
// des Fensters auf eine Fassung mit dem Feld wechselt, wird nie gezählt (seine Pause
// ist kürzer als die Tage seit Fensterbeginn); darum ist die Zahl nur dann glaubhaft,
// wenn fast alle Meldungen das Feld tragen. Sie liegt nie unter dem höchsten Tageswert.
export function distinctSpan(pauses, today, n) {
  const first = pauseStart(pauses);
  const days = lastDays(today, n).filter((t) => first !== null && t >= first);
  const vollAb = first === null ? null : dayBefore(first, -n);
  if (!days.length) return { nutzer: 0, mit: 0, alle: 0, ab: null, tage: 0, voll: false, vollAb, ohne: 1, schnitt: 0, bereit: false };
  const u = distinctUsers(pauses, days);
  const perDay = {};
  for (const r of pauses) if (days.indexOf(r.tag) >= 0) perDay[r.tag] = (perDay[r.tag] || 0) + r.n;
  const top = Math.max(0, ...days.map((t) => perDay[t] || 0));
  const ohne = u.alle ? (u.alle - u.mit) / u.alle : 1;
  const voll = days.length === n;
  return { nutzer: Math.max(u.nutzer, top), mit: u.mit, alle: u.alle, ab: days[0], tage: days.length, voll, vollAb,
    ohne, schnitt: u.alle / days.length, bereit: voll && ohne <= 0.05 };
}

// e4) Die Fenster 7 und 30 Tage zusammen. Beide Zahlen sind Untergrenzen (wer
// zuerst mit einer älteren Fassung meldete, fehlt), das größere Fenster enthält
// aber das kleinere: sein Wert ist nie kleiner als der des kleineren.
export function distinctBoth(pauses, today) {
  const w7 = distinctSpan(pauses, today, 7), w30 = distinctSpan(pauses, today, 30);
  if (w30.nutzer < w7.nutzer) w30.nutzer = w7.nutzer;
  return { w7, w30 };
}

// f) Anteil der Meldungen je Funktion im Zeitraum (`fn` = funktionen_nutzer
// [{ tag, funktion, gruppe, n }], `groups` = meldungen_gruppe [{ tag, gruppe, n }]).
// Grundmenge sind alle Meldungen, auch ältere Fassungen. Gibt { basis,
// gruppen: { g: basis }, je: { f: { n, anteil, gruppen: { g: n } } }, ab, tage,
// voll } zurück: Die Tabellen gibt es erst seit einem bestimmten Tag; ab = erster
// Tag des Zeitraums mit Zahlen (null ohne), tage = Tage mit Zahlen, voll = der
// ganze Zeitraum ist abgedeckt.
export function featureShares(fn, groups, days) {
  const set = new Set(days);
  const out = { basis: 0, gruppen: Object.create(null), je: Object.create(null), ab: null, tage: 0, voll: false };
  let first = null;
  for (const r of groups) if (r.n > 0 && (first === null || r.tag < first)) first = r.tag;
  if (first !== null) {
    const used = days.filter((t) => t >= first);
    out.tage = used.length; out.ab = used.length ? used[0] : null; out.voll = used.length === days.length;
  }
  for (const r of groups) if (set.has(r.tag)) { out.basis += r.n; out.gruppen[r.gruppe] = (out.gruppen[r.gruppe] || 0) + r.n; }
  for (const r of fn) {
    if (!set.has(r.tag)) continue;
    const f = out.je[r.funktion] = out.je[r.funktion] || { n: 0, anteil: null, gruppen: Object.create(null) };
    f.n += r.n; f.gruppen[r.gruppe] = (f.gruppen[r.gruppe] || 0) + r.n;
  }
  for (const k of Object.keys(out.je)) out.je[k].anteil = out.basis ? Math.min(1, out.je[k].n / out.basis) : null;
  return out;
}

// Wochenverlauf einer Funktion: je Woche (Montag bis Sonntag, ohne den
// laufenden Tag) ihr Anteil an den Meldungen, ab der ersten Woche mit Meldungen.
export function featureWeekly(fn, groups, feature, today) {
  const base = {}, used = {};
  let first = null;
  for (const r of groups) { base[r.tag] = (base[r.tag] || 0) + r.n; if (first === null || r.tag < first) first = r.tag; }
  for (const r of fn) if (r.funktion === feature) used[r.tag] = (used[r.tag] || 0) + r.n;
  const last = dayBefore(today, 1);
  if (first === null || first > last) return [];
  const out = [];
  for (let start = monday(first); start <= last; start = dayBefore(start, -7)) {
    let b = 0, u = 0;
    for (let i = 0; i < 7; i++) { const t = dayBefore(start, -i); if (t > last) break; b += base[t] || 0; u += used[t] || 0; }
    out.push({ ab: start, anteil: b ? Math.min(1, u / b) : null, basis: b });
  }
  return out;
}

// g) Bleiben sie, je Startwoche: die Neuen der Woche (Alter 0). Neueste Woche
// zuerst, nur Wochen, die den Zeitraum berühren, und nur ab der ersten
// Alters-Meldung.
export function cohortTable(ages, days, today) {
  const first = firstAge(ages);
  if (first === null) return [];
  const at = {};
  for (const r of ages) if (r.tage === 0) at[r.tag] = (at[r.tag] || 0) + r.n;
  const last = dayBefore(today, 1);
  const out = [];
  for (let start = monday(days[0]); start <= days[days.length - 1]; start = dayBefore(start, -7)) {
    const starts = [];
    for (let i = 0; i < 7; i++) { const t = dayBefore(start, -i); if (t >= first && t <= last) starts.push(t); }
    if (!starts.length) continue;
    out.push({ ab: start, neu: starts.reduce((a, t) => a + (at[t] || 0), 0) });
  }
  return out.reverse();
}

// g2) Kam wieder: von den Neuen eines Starttags, wie viele in einem Fenster nach
// dem Start (`key` w1 = Alter 1 bis 6, w2 = Alter 7 bis 13, `lo`/`hi` dieselben
// Grenzen) mindestens einmal gemeldet haben. `rows` = [{ start, fenster, n }] aus
// `rueckkehr` (je Installation und Fenster nur die erste Meldung), `ab` = erster
// Tag, ab dem es diese Zähler gibt (null = noch nie geschrieben). Gezählt werden
// nur Starttage, deren Fenster ganz ab `ab` liegt und schon vorbei ist, sonst
// fehlen Meldungen. Fehlt bei mehr als 5 % der Meldungen im Fenster die Pause
// (Fassungen vor 5.8.2), gibt es keinen Anteil: wer so meldet, ist nicht zu erkennen.
// grund: 'keine' = kein Starttag zählbar, 'ohne' = zu viele Meldungen ohne Pause.
export function comebackCount(rows, ages, ab, today, starts, key, lo, hi) {
  const sum = {}, fresh = {};
  for (const r of rows) sum[r.start + '|' + r.fenster] = (sum[r.start + '|' + r.fenster] || 0) + r.n;
  for (const r of ages) if (r.tage === 0) fresh[r.tag] = (fresh[r.tag] || 0) + r.n;
  const from = ab === null ? null : dayBefore(ab, lo);
  let tage = 0, neu = 0, kept = 0, x = 0, all = 0;
  for (const t of starts) {
    if (from === null || t < from || dayBefore(t, -hi) >= today) continue;
    tage++; neu += fresh[t] || 0; kept += sum[t + '|' + key] || 0;
    x += sum[t + '|' + key + 'x'] || 0; all += sum[t + '|' + key + 'a'] || 0;
  }
  const ohne = all ? x / all : 0;
  const grund = !tage || !neu ? 'keine' : ohne > 0.05 ? 'ohne' : null;
  return { tage, von: starts.length, neu, n: kept, ohne, grund,
           anteil: grund === null ? Math.min(1, kept / neu) : null, teil: tage < starts.length };
}

// g3) Die Kachel: „kam in Woche 2 (key w2) oder Woche 1 (w1) wieder“ für die
// letzten `days.length` Starttage, deren Fenster schon vorbei ist, dazu die ebenso
// vielen davor. Nicht die Neuen des gewählten Zeitraums: von denen ist das Fenster
// meist noch nicht zu Ende. `ab` = erster Tag, an dem überhaupt eine Zahl möglich
// ist (null ohne Zähler). von/bis = die Starttage der Zahl.
export function comebackSpan(rows, ages, ab, today, days, key) {
  const lo = key === 'w1' ? 1 : 7, hi = key === 'w1' ? 6 : 13;
  const end = dayBefore(today, hi + 1), len = days.length;
  const now = spanDays(dayBefore(end, len - 1), end);
  const before = spanDays(dayBefore(end, 2 * len - 1), dayBefore(end, len));
  return { jetzt: comebackCount(rows, ages, ab, today, now, key, lo, hi),
           vorher: comebackCount(rows, ages, ab, today, before, key, lo, hi),
           von: now[0], bis: end, ab: ab === null ? null : dayBefore(ab, lo - hi - 1) };
}

// g3a) Der erste Tag, an dem Woche 2 einer ganzen Startwoche (Montag bis Sonntag)
// gezählt ist. `ab` wie bei comebackCount. Vorher gibt es keine Zahl für Woche 2:
// einzelne Starttage allein wären zu wenige und zeigten leicht 0 %.
export function comebackFirstWeek(ab) {
  const from = dayBefore(ab, 7);
  let start = monday(from);
  if (start < from) start = dayBefore(start, -7);
  return dayBefore(start, -20);
}

// g3b) Ab wann Meldungen von Fassungen ab `ver` (zum Beispiel '5.10.0-rc0') den
// Rest verdrängt haben: der erste Tag, ab dem bis gestern jeder Tag mindestens den
// Anteil `min` (0 bis 1) seiner Meldungen von solchen Fassungen hat. `tage` =
// [{ tag, version, n }]. null, wenn gestern noch nicht reicht oder es keine Tage gibt.
// Monat 2 (Alter 30 bis 59) kennt nur diese Fassungen; solange viele ältere
// Fassungen im Fenster melden, fehlen ihre Installationen in der Zahl.
export function modernSince(tage, today, ver, min) {
  const tot = {}, mod = {};
  for (const r of tage) {
    tot[r.tag] = (tot[r.tag] || 0) + r.n;
    if (cmpVersion(r.version, ver) >= 0) mod[r.tag] = (mod[r.tag] || 0) + r.n;
  }
  const list = Object.keys(tot).filter((t) => t < today).sort();
  let from = null;
  for (let i = list.length - 1; i >= 0; i--) {
    if ((mod[list[i]] || 0) / tot[list[i]] < min) break;
    from = list[i];
  }
  return from;
}

// g4) Wie g), je Startwoche, aber mit Woche 1, Woche 2 und Monat 2 (kam wieder).
// Jede Zelle ist das Ergebnis von comebackCount über die Starttage der Woche,
// oder null, wenn noch kein Starttag der Woche zählbar ist. Neueste Woche zuerst.
// `modern` = Ergebnis von modernSince (null = es gibt noch keinen solchen Tag):
// Monat 2 zählt erst, wenn sein Fenster ganz ab diesem Tag liegt.
export function comebackTable(rows, ages, ab, days, today, modern) {
  const first = firstAge(ages);
  if (first === null) return [];
  const last = dayBefore(today, 1);
  const abM2 = ab === null || modern === null || modern === undefined ? null : (modern > ab ? modern : ab);
  const out = [];
  for (let start = monday(days[0]); start <= days[days.length - 1]; start = dayBefore(start, -7)) {
    const starts = [];
    for (let i = 0; i < 7; i++) { const t = dayBefore(start, -i); if (t >= first && t <= last) starts.push(t); }
    if (!starts.length) continue;
    const cell = (key, lo, hi, from) => { const c = comebackCount(rows, ages, from, today, starts, key, lo, hi); return c.tage ? c : null; };
    out.push({ ab: start, w1: cell('w1', 1, 6, ab), w2: cell('w2', 7, 13, ab), m2: cell('m2', 30, 59, abM2) });
  }
  return out.reverse();
}

// Je Tag: wie viele Meldungen insgesamt und je Version (`tage` = [{ tag, version, n }]).
function perDayVersion(tage) {
  const tot = {}, ver = {};
  for (const r of tage) {
    tot[r.tag] = (tot[r.tag] || 0) + r.n;
    const m = ver[r.tag] = ver[r.tag] || {};
    m[r.version] = (m[r.version] || 0) + r.n;
  }
  return { tot, ver };
}
function shareAtLeast(pv, day, tag) {
  const m = pv.ver[day];
  if (!m || !pv.tot[day]) return null;
  let n = 0;
  for (const v of Object.keys(m)) if (cmpVersion(v, tag) >= 0) n += m[v];
  return n / pv.tot[day];
}

// h) Update-Annahme: je Tag der Anteil der Aktiven auf der jeweils neuesten
// fertigen Version (oder neuer), die an dem Tag schon draußen war
// (`marks` = releaseMarks). Gibt [{ tag, version, anteil }] zurück; anteil null
// ohne Meldungen oder ohne Version.
export function adoption(tage, marks, days) {
  const pv = perDayVersion(tage);
  return days.map((t) => {
    let cur = null;
    for (const m of marks) if (m.am <= t) cur = m;
    return { tag: t, version: cur ? cur.tag : null, anteil: cur ? shareAtLeast(pv, t, cur.tag) : null };
  });
}

// i) Je fertiger Version: nach wie vielen Tagen `goal` (0,8) der Aktiven auf
// ihr oder neuer waren, und der Anteil gestern. Nur Versionen, deren
// Erscheinungstag in den Daten liegt (sonst begänne die Zählung zu spät).
// Neueste zuerst: [{ tag, am, tage (oder null), jetzt }].
export function daysToShare(tage, marks, today, goal) {
  const pv = perDayVersion(tage);
  const known = Object.keys(pv.tot).sort();
  const last = dayBefore(today, 1);
  const out = [];
  for (const m of marks) {
    if (!known.length || known[0] > m.am || m.am > last) continue;
    let reached = null;
    for (const t of spanDays(m.am, last)) {
      const s = shareAtLeast(pv, t, m.tag);
      if (s !== null && s >= goal) { reached = Math.round((Date.parse(t) - Date.parse(m.am)) / 86400000); break; }
    }
    out.push({ tag: m.tag, am: m.am, tage: reached, jetzt: shareAtLeast(pv, last, m.tag) });
  }
  return out.reverse();
}

// i2) The card for the newest finished release (last entry of `marks`), also when
// it came out today. Returns { wert, text }, or null without any release. On the
// release day the text says so and quotes yesterday's share of the release before.
export function newestCard(tage, marks, today) {
  const latest = marks.length ? marks[marks.length - 1] : null;
  if (!latest) return null;
  const yesterday = adoption(tage, marks, [dayBefore(today, 1)])[0];
  const pct = (x) => Math.round(x * 100) + ' %';
  if (latest.am >= today) {
    const before = !yesterday.version ? '' : yesterday.anteil === null ? ' Gestern kam keine Meldung.'
      : ' Gestern liefen ' + pct(yesterday.anteil) + ' auf ' + yesterday.version + ' oder neuer.';
    return { wert: latest.tag + ' · seit heute',
             text: 'Seit heute draußen; wie viele umgestiegen sind, zeigt sich ab morgen.' + before };
  }
  if (yesterday.anteil === null) return { wert: latest.tag, text: 'Gestern kam keine Meldung.' };
  const own = daysToShare(tage, marks, today, 0.8)[0];
  const reached = own && own.tag === latest.tag ? own.tage : null;
  return { wert: latest.tag, text: 'Gestern liefen ' + pct(yesterday.anteil) + ' der Aktiven auf ' + latest.tag + ' oder neuer'
    + (reached !== null ? ', 80 % waren nach ' + reached + (reached === 1 ? ' Tag' : ' Tagen') + ' erreicht.'
      : ', seit ' + latest.am.slice(8, 10) + '.' + latest.am.slice(5, 7) + '.') };
}

// i3) The days of the adoption chart: a release of today adds today at the right
// edge, if the period ends yesterday.
export function adoptionDays(days, marks, today) {
  const ends = days.length && days[days.length - 1] === dayBefore(today, 1);
  return ends && marks.some((m) => m.am === today) ? days.concat(today) : days;
}

// Der Median einer Zahlenliste, null wenn leer.
export function median(list) {
  if (!list.length) return null;
  const s = list.slice().sort((a, b) => a - b), h = Math.floor(s.length / 2);
  return s.length % 2 ? s[h] : (s[h - 1] + s[h]) / 2;
}

// j) Wo stolpern sie? Die größten Hürden im Zeitraum in Klartext, höchstens
// `max`. Quellen: Fehlgriffe (A sofort verlassen, dann B), Suchen ohne Treffer,
// Seiten, die oft erst nach 4 oder mehr Klicks erreicht wurden, und
// Einrichtungsschritte, die Meldungen neuer Installationen noch nicht geschafft
// haben. `x` = { fehlgriffe, handlungen, klicks, einrichtung } (Zeilen der
// Tabellen), `names` = { seite(p), schritt(k), alias(p), schritte: [Kennungen] }.
// Sortiert nach der Zahl der betroffenen Vorgänge: [{ art, titel, detail, n }].
// ⚠ Keine Konstanten außerhalb der Funktionen: ins Skript der Seite kommen nur sie.
export function stumbles(x, days, names, max) {
  const set = new Set(days);
  const sum = (rows, key) => { const m = Object.create(null);
    for (const r of rows || []) if (set.has(r.tag)) { const k = key(r); m[k] = (m[k] || 0) + r.n; } return m; };
  const out = [];
  const miss = sum(x.fehlgriffe, (r) => names.alias(r.von) + '>' + names.alias(r.nach));
  for (const k of Object.keys(miss)) {
    const [a, b] = k.split('>');
    if (a === b) continue;
    out.push({ art: 'fehlgriff', n: miss[k], titel: 'Öffnen „' + names.seite(a) + '“ und wechseln gleich zu „' + names.seite(b) + '“',
      detail: miss[k] + ' mal: Wer zu „' + names.seite(b) + '“ will, landet erst auf „' + names.seite(a) + '“.' });
  }
  const acts = sum(x.handlungen, (r) => r.handlung);
  const used = acts.suche_benutzt || 0;
  const none = used ? Math.min(used, acts.suche_ohne_treffer || 0) : 0;
  if (none) out.push({ art: 'suche', n: none, titel: 'Die Suche findet nichts',
    detail: none + ' von ' + used + ' Suchen blieben ohne Treffer. Sie suchen etwas, das es nicht gibt oder anders heißt.' });
  const many = 4;
  const far = sum((x.klicks || []).filter((r) => Number(r.klicks) >= many), (r) => names.alias(r.seite));
  const reach = sum(x.klicks, (r) => names.alias(r.seite));
  for (const p of Object.keys(far)) {
    out.push({ art: 'klicks', n: far[p], titel: '„' + names.seite(p) + '“ ist schwer zu finden',
      detail: far[p] + ' von ' + reach[p] + ' mal erst nach ' + many + ' oder mehr Klicks erreicht.' });
  }
  // Jeder bekannte Schritt, auch einer ohne jede Zeile (den hat dann niemand geschafft).
  const setup = sum(x.einrichtung, (r) => r.schritt);
  const base = setup._basis || 0;
  for (const k of names.schritte) {
    const stuck = Math.max(0, base - (setup[k] || 0));
    if (stuck) out.push({ art: 'einrichtung', n: stuck, titel: 'Neue schaffen „' + names.schritt(k) + '“ nicht',
      detail: stuck + ' von ' + base + ' Meldungen neuer Installationen (bis 7 Tage alt, je Tag eine) ohne diesen Schritt, also '
        + Math.round((stuck / base) * 100) + ' %.' });
  }
  return out.sort((a, b) => b.n - a.n || (a.titel < b.titel ? -1 : a.titel > b.titel ? 1 : 0)).slice(0, max);
}

// k) Meldungen je Version im Zeitraum (`tage` = [{ tag, version, n }], `days`
// der Zeitraum, `recent` die letzten Tage zum Vergleich, `marks` = releaseMarks).
// Anteil = Meldungen der Version geteilt durch alle Meldungen im Zeitraum, also
// nach Tagen gewichtet: eine Version, die nur 5 von 30 Tagen draußen war, kann
// nicht mehr als diese 5 Tage tragen. anteil7 = derselbe Anteil nur über
// `recent`, seit = Tag der Veröffentlichung (null, wenn unbekannt). Größte
// zuerst, bei Gleichstand die neuere Version.
export function versionShares(tage, days, recent, marks) {
  const set = new Set(days), set2 = new Set(recent);
  const n = Object.create(null), n2 = Object.create(null);
  let all = 0, all2 = 0;
  for (const r of tage) {
    if (set.has(r.tag)) { n[r.version] = (n[r.version] || 0) + r.n; all += r.n; }
    if (set2.has(r.tag)) { n2[r.version] = (n2[r.version] || 0) + r.n; all2 += r.n; }
  }
  const since = Object.create(null);
  for (const m of marks) since[String(m.tag).replace(/^v/, '')] = m.am;
  return Object.keys(n).map((v) => ({ version: v, n: n[v], anteil: all ? n[v] / all : null,
    anteil7: all2 ? (n2[v] || 0) / all2 : null, seit: since[v] || null }))
    .sort((a, b) => (b.n - a.n) || cmpVersion(b.version, a.version));
}

// l) Die meistgenutzte Version an einem Tag: { version, anteil } oder null.
export function topVersion(tage, day) {
  const m = Object.create(null);
  let all = 0;
  for (const r of tage) if (r.tag === day) { m[r.version] = (m[r.version] || 0) + r.n; all += r.n; }
  const best = Object.keys(m).reduce((a, v) => (a === null || m[v] > m[a] || (m[v] === m[a] && cmpVersion(v, a) > 0) ? v : a), null);
  return best === null ? null : { version: best, anteil: m[best] / all };
}

// m) Zeilen für sortierbare Tabellen und Listen nach der Spalte `key`
// (`dir` 'auf' oder 'ab'). Text nach deutscher Reihenfolge, fehlende Werte
// immer unten; bei Gleichstand bleibt die bisherige Reihenfolge.
export function sortRows(rows, key, dir) {
  const f = dir === 'ab' ? -1 : 1;
  const none = (v) => v === null || v === undefined;
  return rows.slice().sort((a, b) => {
    const x = a[key], y = b[key];
    if (none(x) || none(y)) return none(x) - none(y);
    return f * (typeof x === 'string' ? x.localeCompare(y, 'de') : x - y);
  });
}

// Alle Funktionen, in der Reihenfolge, in der client.js sie einsetzt.
export const ERFOLG = [dayBefore, spanDays, lastDays, prevSpan, weekDays, monday, trend, activeSpan, firstAge,
  newSpan, newSince, downloadsSpan, sumDays, firstData, topChannel, channelList, weeklyActive,
  releaseMarks, cmpVersion, distinctUsers, pauseStart, distinctSpan, distinctBoth, featureShares, featureWeekly,
  cohortTable, comebackCount, comebackSpan, comebackFirstWeek, modernSince, comebackTable, perDayVersion, shareAtLeast, adoption, daysToShare, newestCard, adoptionDays, median, stumbles, versionShares, topVersion, sortRows,
  firstActive, compareFrom];
