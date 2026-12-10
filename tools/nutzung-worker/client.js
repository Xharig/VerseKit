// SPDX-License-Identifier: GPL-3.0-only
//
// Das Skript der Übersicht (läuft im Browser). Es steht als Text hier, weil der
// Worker es in die Seite einsetzt; dashboard.js liefert die Hülle und den Stil.
// ⚠ Im Text darf weder ein Gravis noch ein Dollar mit geschweifter Klammer noch
// ein Rückwärtsschrägstrich stehen (Vorlage-Zeichenkette): Texte also mit "+"
// zusammensetzen.
//
// Aufbau: sechs Blöcke, jeder mit einer Frage als Überschrift,
// das Wichtigste groß oben, Einzelheiten nur auf Klick, EIN Zeitraum für die
// ganze Seite mit Vergleich zum gleich langen Vorzeitraum, je Kachel ein Satz
// „Was heißt das?“. Alles, was keine Frage beantwortet, steht eingeklappt unter
// „Rohdaten“.

import { PAGES, ROUTES, ROUTES_V5, ACTIONS, SEARCH, MERGED, TILES, MAX_CLICKS,
  EVENTS, SETUP_STEPS, WINDOW_STEPS, FEATURES } from './pages.js';
import { ERFOLG } from './erfolg.js';

// Die Rechnungen als Quelltext (erfolg.js, dort in Node geprüft). `export`
// steht nicht im Text einer Funktion.
// ⚠ Der Bündler von wrangler setzt beim Hochladen Aufrufe `__name(fn, "…")`
// in den Quelltext; ohne die Zeile davor bricht die Seite im Browser ab.
const successCode = () => 'const __name = (f) => f;\n' + ERFOLG.map((f) => f.toString()).join('\n');

// Für das Skript der Seite: als JSON, `<` maskiert, damit kein Name das
// Skript-Element beenden kann.
const asScript = (value) => JSON.stringify(value).replace(/</g, '\\u003c');

// Kleinste Gruppe, die die Übersicht bei „Bleiber gegen Neue“ zeigt.
export const MIN_GROUP = 5;

export function clientScript() {
  return `(() => {
'use strict';
const $ = (t, a = {}, kids = []) => {
  const e = document.createElement(t);
  // ⚠ style NICHT als Attribut: Die Content-Security-Policy erlaubt Stil nur
  // mit Einmal-Wert und blockiert style="…". Über das Stil-Objekt gesetzt, ist es erlaubt.
  for (const [k, v] of Object.entries(a)) {
    if (k === 'text') e.textContent = v;
    else if (k === 'style') e.style.cssText = v;
    else e.setAttribute(k, v);
  }
  for (const c of kids) e.appendChild(c);
  return e;
};
const NS = 'http://www.w3.org/2000/svg';
const s = (t, a = {}) => { const e = document.createElementNS(NS, t);
  for (const [k, v] of Object.entries(a)) e.setAttribute(k, v); return e; };
// Neu bei jedem Laden: nach Mitternacht (UTC) verschiebt sich der Zeitraum mit.
let today = new Date().toISOString().slice(0, 10);
const short = (t) => t.slice(8, 10) + '.' + t.slice(5, 7) + '.';
let land;
try { land = new Intl.DisplayNames(['de'], { type: 'region' }); } catch (e) { land = null; }
const landName = (c) => c === 'XX' ? 'unbekannt' : c === 'T1' ? 'Tor' : (land && land.of(c)) || c;
const NAMES = { overlay: { immer: 'immer sichtbar', popup: 'nur bei neuen Bauplänen' },
  mod: { basetool: 'Basetool', schiffe: 'Schiffe', werkstatt: 'Herstellung', bergbau: 'Bergbau & Raffinerien',
    bergung: 'Bergung', handel: 'Handel', beschaffung: 'Beschaffung', statistiken: 'Statistik' } };
const langName = (c) => ({ de: 'Deutsch', en: 'Englisch', fr: 'Französisch', es: 'Spanisch', it: 'Italienisch',
  pt: 'Portugiesisch', pl: 'Polnisch', zh: 'Chinesisch', ja: 'Japanisch', ko: 'Koreanisch', ru: 'Russisch', xx: 'unbekannt' }[c] || c);
// Kennung einer Übersetzungsquelle als „Sprache · Quelle“; Unbekanntes zeigt die Kennung selbst.
const TR_LANG = { de: 'Deutsch', en: 'Englisch', fr: 'Französisch', it: 'Italienisch', es: 'Spanisch',
  pt: 'Portugiesisch (PT)', ptbr: 'Portugiesisch (BR)', tr: 'Türkisch', bar: 'Bayrisch', nl: 'Niederländisch' };
const TR_FIXED = { starstrings: 'Englisch · StarStrings', original: 'Englisch · aus dem Spiel',
  eigene: 'eigene Adresse', ungewaehlt: 'nie gewählt', nicht_anfassen: 'Nicht anfassen',
  keine: 'keine (vor 5.6)', andere: 'andere' };
const trName = (c) => {
  if (TR_FIXED[c]) return TR_FIXED[c];
  const m = /^(dymerz|luftwerft)_(.+)$/.exec(c);
  if (!m) return c;
  const who = m[1] === 'dymerz' ? 'Dymerz' : 'Luftwerft';
  return (TR_LANG[m[2]] || m[2]) + ' · ' + who;
};
const PAGES = ${asScript(PAGES)};
const ROUTES = ${asScript({ ...ROUTES, ...ROUTES_V5 })};
const ACTIONS = ${asScript(ACTIONS)};
const SEARCH = ${asScript(SEARCH)};
const MERGED = ${asScript(MERGED)};
const TILES = ${asScript(TILES)};
const EVENTS = ${asScript(EVENTS)};
const SETUP_STEPS = ${asScript(SETUP_STEPS)};
const WINDOW_STEPS = ${asScript(WINDOW_STEPS)};
const FEATURES = ${asScript(Object.fromEntries(Object.entries(FEATURES).map(([k, v]) => [k, v.name])))};
const MAX_CLICKS = ${MAX_CLICKS};
const MIN_GROUP = ${MIN_GROUP};
${successCode()}
// Zahlen deutsch: 59,3 und 1.234.
const num1 = (v) => v.toLocaleString('de-DE', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const int = (v) => Math.round(v).toLocaleString('de-DE');
const pct0 = (x) => Math.round(x * 100) + ' %';
// Seite, unter der eine Kennung gezählt wird (MERGED, sonst sie selbst).
const alias = (p) => MERGED[p] || p;
// Farben: gesamt Neon, Vorzeitraum leise und gestrichelt; Windows blau, Linux
// orange (auch für Farbschwache trennbar); die Wege nach Okabe und Ito.
const C_ALL = 'var(--neon)', C_PREV = 'var(--leise)', C_WIN = 'var(--win)', C_LIN = 'var(--lin)';
const ROUTE_COLORS = { seitenleiste: 'var(--neon)', sprung: 'var(--weg-blau)', overlay: 'var(--lin)',
  tray: 'var(--weg-rosa)', start: 'var(--weg-grau)', karte: 'var(--weg-rot)', pfad: 'var(--weg-eis)',
  suche: 'var(--weg-suche)' };
const pageName = (p) => (PAGES[p] || ['', p])[1];
const stepName = (k) => (Number(k) >= MAX_CLICKS ? MAX_CLICKS + '+' : String(k));
const clicksText = (k) => stepName(k) + (stepName(k) === '1' ? ' Klick' : ' Klicks');
const NONE = '–';

let lastData = null;
// Wohin card() die Abschnitte der Rohdaten hängt.
let target = null;

// ------------------------------------------------------------ Bausteine

// Ein Frage-Block: Überschrift als Frage, darunter der Inhalt. Gibt den Inhalt zurück.
function block(frage, id) {
  const sec = $('section', { class: 'block frage', id: 'b-' + id, 'aria-labelledby': 'h-' + id });
  sec.appendChild($('h2', { id: 'h-' + id, text: frage }));
  const body = $('div', { class: 'inhalt' });
  sec.appendChild(body);
  document.getElementById('daten').appendChild(sec);
  return body;
}

// Ein Abschnitt der Rohdaten: Überschrift plus Inhalt. kind 'halb' = zwei nebeneinander.
function card(title, kind) {
  const sec = $('section', { class: 'block' + (kind ? ' ' + kind : '') });
  sec.appendChild($('h3', { text: title }));
  const body = $('div', { class: 'inhalt' });
  sec.appendChild(body);
  (target || document.getElementById('daten')).appendChild(sec);
  return body;
}

// Einzelheiten auf Klick: zugeklappt, mit Titel. Gibt den Inhalt zurück.
function mehr(parent, title) {
  const body = $('div', { class: 'mehr-inhalt' });
  parent.appendChild($('details', { class: 'mehr' }, [$('summary', { text: title }), body]));
  return body;
}

// Wie gezählt wird: zugeklappt, auf Klick.
const erklaerung = (text) => $('details', { class: 'erklaerung' }, [$('summary', { text: 'So wird gezählt' }), $('p', { class: 'hinweis', text })]);

// Sind Plattform oder Version gewählt und greifen in diesem Block nicht: sichtbar sagen.
function notLinked(parent) {
  if (!filterOn()) return;
  parent.appendChild($('p', { class: 'nichtverknuepft', text: 'Der Filter Plattform/Version greift hier nicht: Diese Zahlen werden bewusst getrennt von System und Version gezählt. Sie gelten für alle.' }));
}

function chevron() {
  const e = s('svg', { class: 'ic chev', viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', 'stroke-width': 2,
    'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'aria-hidden': 'true' });
  e.appendChild(s('path', { d: 'm6 9 6 6 6-6' }));
  return e;
}

// Eine Kachel: Frage, große Zahl, Pfeil zum Vorzeitraum (Zeichen UND Farbe),
// darunter „Was heißt das?“ in einem Satz. Wartet sie auf eine Fassung, steht
// das an der Stelle der Zahl.
function tile(frage, value, tr, was, waits, small) {
  const line = $('div', { class: 'trend ' + (waits || !tr ? 'keiner' : tr.art) });
  if (!waits && tr && tr.pfeil) line.appendChild($('span', { class: 'pfeil', 'aria-hidden': 'true', text: tr.pfeil }));
  line.appendChild(document.createTextNode(waits ? 'noch keine Daten' : tr ? tr.text : ''));
  const parts = [
    $('div', { class: 'l frage-l', text: frage }),
    $('div', { class: 'v' + (waits ? ' wartet' : ''), text: waits || value }), line,
    $('p', { class: 'was' }, [$('strong', { text: 'Was heißt das? ' }), document.createTextNode(was)])];
  if (small) parts.push($('p', { class: 'leise', text: small }));
  return $('div', { class: 'kpi' }, parts);
}
function tiles(parent, list, cls) {
  parent.appendChild($('div', { class: 'winkel datenblatt' }, [$('div', { class: 'zellen' }, [
    $('div', { class: 'kpis ' + (cls || 'vier') }, list)])]));
}

// Farbmuster der Legende; gestrichelt wie die Linie im Diagramm.
function swatch(color, dash) {
  const i = $('i', { class: 'sw' });
  i.style.cssText = dash
    ? 'background:repeating-linear-gradient(90deg,' + color + ' 0 6px,transparent 6px 10px)'
    : 'background:' + color;
  return i;
}
function legend(items) {
  return $('div', { class: 'legende' }, items.map((it) =>
    $('span', {}, [swatch(it.color, it.dash), document.createTextNode(it.name)])));
}

// Die Diagramme werden bei jeder Breite neu gezeichnet, damit die Schrift am
// Handy lesbar bleibt (sonst schrumpft eine feste Zeichenfläche mit).
const charts = [];

// Linien über days (Beschriftung der x-Achse). Je Reihe: name, color, values
// (null = Lücke), dash, fill, width, fmt(v) für den Tipp, dates (eigene Tage
// je Punkt, etwa beim Vorzeitraum; stehen im Tipp in Klammern).
// opts: marks = [{ i, name }] senkrechte Markierungen (Name im Tipp und als
// Titel), when(i) = Text vor dem Doppelpunkt im Tipp, top = feste Obergrenze,
// yfmt(v) = Beschriftung der y-Achse.
function lineChart(parent, days, series, label, opts = {}) {
  const tip = $('p', { class: 'tipp' });
  const holder = $('div', { class: 'diagramm' });
  parent.appendChild($('div', { class: 'winkel bild' }, [tip, holder]));
  const marks = opts.marks || [];
  const names = {};
  for (const m of marks) (names[m.i] = names[m.i] || []).push(m.name);
  const markAt = {};
  for (const i of Object.keys(names)) { const n = names[i];
    markAt[i] = n.length <= 3 ? n.join(', ') : n[0] + ' bis ' + n[n.length - 1] + ' (' + n.length + ' Versionen)'; }
  const keys = series.map((sr) => ({ name: sr.name, color: sr.color, dash: sr.dash }));
  if (marks.length) keys.push({ name: opts.markName || 'fertige Version (Name beim Überfahren)', color: 'var(--leise)', dash: true });
  parent.appendChild(legend(keys));
  const when = opts.when || ((i) => short(days[i]));
  const val = (sr, i) => { const v = sr.values[i]; return v === null || v === undefined ? NONE : sr.fmt ? sr.fmt(v) : int(v); };
  const showDay = (i) => { tip.textContent = when(i) + ': ' + series.map((sr) => sr.name + ' ' + val(sr, i)
      + (sr.dates && sr.dates[i] ? ' (' + short(sr.dates[i]) + ')' : '')).join(' · ')
    + (markAt[i] ? ' · Version ' + markAt[i] : ''); };
  // Obergrenze auf ein Vielfaches von 4, sonst ergeben die fünf Teilstriche krumme Werte.
  const max = Math.max(1, ...series.flatMap((x) => x.values.filter((v) => v !== null && v !== undefined)));
  const top = opts.top || Math.max(4, Math.ceil((max * 1.15) / 4) * 4);
  const yfmt = opts.yfmt || ((v) => String(v));

  function draw() {
    holder.textContent = '';
    const W = Math.max(260, Math.round(holder.clientWidth) || 600), H = W < 520 ? 200 : 250;
    const L = 40, R = 8, T = 8, B = 26;
    const X = (i) => L + (days.length < 2 ? 0 : (i * (W - L - R)) / (days.length - 1));
    const Y = (v) => T + (H - T - B) * (1 - v / top);
    const svg = s('svg', { viewBox: '0 0 ' + W + ' ' + H, width: W, height: H, role: 'img', 'aria-label': label });
    for (let k = 0; k <= 4; k++) {
      const v = Math.round((top * k) / 4), y = Y(v);
      svg.appendChild(s('line', { x1: L, x2: W - R, y1: y, y2: y, stroke: 'var(--linie)' }));
      const t = s('text', { x: L - 6, y: y + 4, 'text-anchor': 'end' }); t.textContent = yfmt(v); svg.appendChild(t);
    }
    // So viele Tagesmarken, wie nebeneinander passen.
    const fit = Math.max(2, Math.floor((W - L - R) / 62));
    const step = Math.max(1, Math.ceil(days.length / fit));
    days.forEach((d, i) => { if ((days.length - 1 - i) % step === 0) {
      const t = s('text', { x: X(i), y: H - 8, 'text-anchor': i === days.length - 1 ? 'end' : i === 0 ? 'start' : 'middle' }); t.textContent = short(d); svg.appendChild(t); } });
    for (const i of Object.keys(markAt)) {
      const mk = s('line', { x1: X(Number(i)), x2: X(Number(i)), y1: T, y2: H - B, stroke: 'var(--leise)',
        'stroke-width': 1, 'stroke-dasharray': '2 3', class: 'marke-linie' });
      const ti = s('title'); ti.textContent = 'Version ' + markAt[i]; mk.appendChild(ti);
      svg.appendChild(mk);
      // Der Versionsname steht oben an der Linie, damit man ihn ohne Überfahren sieht.
      const tx = s('text', { x: X(Number(i)) + 3, y: T + 10, class: 'marke-name' }); tx.textContent = names[i][names[i].length - 1].replace(/^v/, '');
      svg.appendChild(tx);
    }
    const guide = s('line', { y1: T, y2: H - B, stroke: 'var(--linie-hell)', visibility: 'hidden' });
    svg.appendChild(guide);
    for (const sr of series) {
      // Je Stück ohne Lücke eine Linie.
      const parts = [[]];
      sr.values.forEach((v, i) => { if (v === null || v === undefined) { if (parts[parts.length - 1].length) parts.push([]); }
        else parts[parts.length - 1].push(X(i).toFixed(1) + ',' + Y(v).toFixed(1)); });
      for (const p of parts) {
        if (!p.length) continue;
        if (sr.fill && parts.length === 1 && p.length === days.length) svg.appendChild(s('polygon', {
          points: X(0) + ',' + Y(0) + ' ' + p.join(' ') + ' ' + X(days.length - 1) + ',' + Y(0), fill: sr.color, opacity: '0.12' }));
        const line = { points: p.join(' '), fill: 'none', stroke: sr.color, 'stroke-width': sr.width || 2,
          'stroke-linejoin': 'round', 'stroke-linecap': 'round' };
        if (sr.dash) line['stroke-dasharray'] = '7 5';
        if (p.length === 1) { const [cx, cy] = p[0].split(','); svg.appendChild(s('circle', { cx, cy, r: 2.5, fill: sr.color })); }
        else svg.appendChild(s('polyline', line));
      }
    }
    // Genaue Werte beim Überfahren oder Antippen; sonst der letzte Tag.
    const at = (ev) => {
      const r = svg.getBoundingClientRect(); const x = ((ev.clientX - r.left) / r.width) * W;
      const i = Math.max(0, Math.min(days.length - 1, Math.round(((x - L) / (W - L - R)) * (days.length - 1))));
      guide.setAttribute('x1', X(i)); guide.setAttribute('x2', X(i)); guide.setAttribute('visibility', 'visible');
      showDay(i);
    };
    svg.addEventListener('pointermove', at);
    svg.addEventListener('pointerdown', at);
    svg.addEventListener('pointerleave', () => { guide.setAttribute('visibility', 'hidden'); showDay(days.length - 1); });
    holder.appendChild(svg);
    holder.dataset.breite = String(holder.clientWidth);
  }
  showDay(days.length - 1);
  charts.push({ holder, draw });
  draw();
}

// Neu zeichnen, was seit dem letzten Mal breiter oder schmaler geworden ist
// (auch nach dem Aufklappen: zugeklappt hat ein Diagramm keine Breite).
const redraw = () => { for (const c of charts) if (c.holder.dataset.breite !== String(c.holder.clientWidth)) c.draw(); };
let resizeTimer = 0;
window.addEventListener('resize', () => { clearTimeout(resizeTimer); resizeTimer = setTimeout(redraw, 150); });
document.addEventListener('toggle', () => redraw(), true);

// Knopf „Alle zeigen": in der Liste die Zeilen ab dem Grenzwert ein- und ausklappen.
function foldButton(parent, label, onToggle) {
  const b = $('button', { type: 'button', class: 'knopf klein leise' });
  b.addEventListener('click', () => { const open = onToggle(); b.textContent = label(open); b.setAttribute('aria-expanded', String(open)); });
  parent.appendChild($('div', { class: 'mehrzeile' }, [b]));
  return b;
}

// Balkenlisten mit mehr als BARS_LIMIT Zeilen zeigen eingeklappt die ersten BARS_SHOWN.
const BARS_SHOWN = 5, BARS_LIMIT = 6;
function bars(parent, rows, fmt) {
  if (!rows.length) { parent.appendChild($('div', { class: 'empty', text: 'Noch keine Daten.' })); return; }
  const max = Math.max(...rows.map((r) => r[1]), 1e-9);
  const extra = [];
  const fold = rows.length > BARS_LIMIT;
  const list = $('div', { class: 'liste' });
  rows.forEach(([label, v, more], i) => {
    const fill = $('div', { class: 'fill' }); fill.style.width = ((v / max) * 100).toFixed(1) + '%';
    const line = $('div', { class: 'bar' }, [
      $('span', { text: label }), $('div', { class: 'track' }, [fill]),
      $('span', { class: 'n', text: fmt(v, more) })]);
    if (fold && i >= BARS_SHOWN) { extra.push(line); line.hidden = true; }
    list.appendChild(line);
  });
  parent.appendChild(list);
  if (!extra.length) return;
  let open = false;
  const label = (o) => (o ? 'Nur die ersten ' + BARS_SHOWN : 'Alle zeigen (' + rows.length + ')');
  const b = foldButton(parent, label, () => { open = !open; for (const x of extra) x.hidden = !open; return open; });
  b.textContent = label(false); b.setAttribute('aria-expanded', 'false');
}

// Versionsnummern absteigend: 4.10.0 vor 4.9.0, eine fertige vor ihren -rc.
const versionDesc = (a, b) => cmpVersion(b, a);

// ------------------------------------------------------------ Zeitraum und Filter

// Zeitraum: 7, 30 oder 90 volle Tage bis gestern, oder eigener (von, bis).
let range = { tage: 30, von: '', bis: '' };
let filter = { system: 'alle', version: 'alle' };
const filterOn = () => filter.system !== 'alle' || filter.version !== 'alle';
const currentDays = () => (range.tage ? lastDays(today, range.tage) : spanDays(range.von, range.bis));
const dayWord = (n) => n + (n === 1 ? ' Tag' : ' Tage');
const spanText = (days) => short(days[0]) + ' bis ' + short(days[days.length - 1]) + ' (' + dayWord(days.length) + ')';
const keep = (r) => (filter.system === 'alle' || r.system === filter.system) && (filter.version === 'alle' || r.version === filter.version);

// ------------------------------------------------------------ Die Seite

function render(d) {
  lastData = d;
  const main = document.getElementById('daten'); main.textContent = '';
  charts.length = 0;
  target = null;
  const days = currentDays(), prev = prevSpan(days);
  const inSpan = new Set(days);
  document.getElementById('zeitraum-text').textContent = 'Zeitraum ' + spanText(days) + ', verglichen mit ' + spanText(prev);
  fillVersions(d);

  // Aktive je Tag, mit dem Filter (nur die Tabelle tage kennt System und Version).
  const rows = d.tage.filter(keep);
  const perDay = {};
  for (const r of rows) perDay[r.tag] = (perDay[r.tag] || 0) + r.n;
  const allDay = {};
  for (const r of d.tage) allDay[r.tag] = (allDay[r.tag] || 0) + r.n;
  // Ohne Filter über die ganze Zeit (für den Vergleich, ob es den Vorzeitraum schon gab).
  const sums = filterOn() ? Object.keys(perDay).map((t) => ({ tag: t, n: perDay[t] })) : (d.tage_summe || []);
  const marks = releaseMarks(d.downloads || [], d.bestand || []);
  const marksIn = (list) => marks.map((m) => ({ i: list.indexOf(m.am), name: m.tag })).filter((m) => m.i >= 0);

  running(d, days, prev, perDay, sums, marksIn);
  features(d, days, prev);
  staying(d, days);
  stumbling(d, days);
  updates(d, days, rows, marks, marksIn);
  who(d, days, inSpan, allDay, rows);
  raw(d, days, inSpan);

  document.getElementById('stand').textContent = 'Stand ' + new Date().toLocaleString('de-DE')
    + ' · lädt alle 10 Minuten neu';
  redraw();
}

// Verschiedene Nutzer: nur ab dem ersten Tag, an dem Meldungen die Pause trugen, und nur
// mit Zahl, wenn das Fenster voll ist und fast alle Meldungen das Feld tragen. Sonst
// steht keine Zahl da: Wer mitten im Fenster auf eine Fassung mit dem Feld wechselt,
// würde fehlen, und die Zahl läge unter den Tagesmeldungen.
function userLine(b, d) {
  const { w7, w30 } = distinctBoth(d.meldungen_pause || [], today);
  const p = $('p', { class: 'nutzer' });
  b.appendChild(p);
  if (w30.ab === null) {
    p.appendChild($('strong', { text: 'Verschiedene Nutzer: ' }));
    p.appendChild(document.createTextNode('noch nicht berechenbar. Es gibt sie ab VerseKit 5.8.2; bis dahin zählt die Seite Tage mit VerseKit, nicht Personen.'));
    return;
  }
  // Der Tagesschnitt hier gilt nur für die Tage mit Pause-Daten, nicht für den Zeitraum oben.
  const avg = int(w7.schnitt) + ' Meldungen (gerechnet über die ' + dayWord(w7.tage) + ' seit ' + short(w7.ab) + ', nicht über den ganzen Zeitraum)';
  if (!w7.bereit) {
    const why = w7.voll ? 'weil noch nicht alle eine Fassung ab 5.8.2 haben' : 'weil das Feld erst seit ' + short(w7.ab) + ' mitgeschickt wird';
    p.appendChild($('strong', { text: 'Verschiedene Nutzer: noch nicht berechenbar (frühestens ab ' + short(w7.vollAb) + '), ' }));
    p.appendChild(document.createTextNode(why + '. Pro Tag sind es im Schnitt ' + avg + '.'));
    return;
  }
  const head = w30.bereit
    ? 'mindestens ' + int(w7.nutzer) + ' in 7 Tagen, mindestens ' + int(w30.nutzer) + ' in 30 Tagen. '
    : 'mindestens ' + int(w7.nutzer) + ' in 7 Tagen. ';
  const rest = w30.bereit ? 'Nur Fassungen ab 5.8.2 liefern das; wer älter meldet, fehlt, die echte Zahl kann höher sein.'
    : 'Für 30 Tage ist es noch nicht berechenbar (frühestens ab ' + short(w30.vollAb) + '). Pro Tag sind es im Schnitt ' + avg + '.';
  p.appendChild($('strong', { text: 'Verschiedene Nutzer: ' + head }));
  p.appendChild(document.createTextNode(rest));
}

// Die Kachel „Bleiben sie?“: Hauptzahl = wer in Woche 2 (Tag 7 bis 13 nach dem Start)
// mindestens einmal wieder gemeldet hat, von den Neuen der letzten Starttage, deren
// Woche 2 schon vorbei ist. Klein daneben die alte Zahl: genau am Tag 7. Bis es genug
// Zähler gibt, steht dort, ab wann die Zahl möglich ist.
function comebackTile(d, days, ages, st, noAges) {
  const cb = comebackSpan(d.rueckkehr || [], ages, d.rueckkehr_ab || null, today, days, 'w2');
  const small = st.jetzt === null ? '' : 'Genau am Tag 7: ' + pct0(st.jetzt) + ' ('
    + int(Math.round(st.jetzt * st.neu)) + ' von ' + int(st.neu) + ' Neuen meldeten genau 7 Tage nach dem Start). Das ist die strengere Zahl: wer am Tag 6 und 9 spielt, fehlt hier.';
  if (noAges) return tile('Bleiben sie?', NONE, null, 'Noch keine Zahl.', 'ab VerseKit 5.2');
  const now = cb.jetzt;
  if (now.anteil === null) {
    const date = cb.ab === null ? null : cb.ab;
    const why = now.grund === 'ohne'
      ? 'weil bei zu vielen Meldungen die Angabe fehlt, wann die letzte war (Fassungen vor 5.8.2)'
      : 'weil die Zähler dafür erst seit ' + (d.rueckkehr_ab ? short(d.rueckkehr_ab) : 'dem Hochladen der neuen Fassung') + ' mitlaufen';
    return tile('Bleiben sie?', NONE, null,
      'Kam in Woche 2 wieder: noch nicht berechenbar' + (date && now.grund !== 'ohne' ? ' (ab ' + short(date) + ')' : '') + ', ' + why + '.',
      date && now.grund !== 'ohne' ? 'ab ' + short(date) : 'noch offen', small);
  }
  const tr = trend(now.anteil, cb.vorher.anteil, 'punkte');
  const of = now.teil ? ' (von diesen ' + dayWord(now.von) + ' zählen erst ' + dayWord(now.tage) + ', der Rest liegt vor dem Beginn der Zähler)' : '';
  return tile('Bleiben sie?', pct0(now.anteil), tr,
    int(now.n) + ' von ' + int(now.neu) + ' Neuen, die vom ' + short(cb.von) + ' bis ' + short(cb.bis)
      + ' starteten, kamen in Woche 2 (Tag 7 bis 13 nach dem Start) mindestens einmal wieder' + of + '.', '', small);
}

// 1. Läuft VerseKit?
function running(d, days, prev, perDay, sums, marksIn) {
  const b = block('Läuft VerseKit?', 'laeuft');
  const ages = d.alter || [];
  const a = activeSpan(sums, days, prev), nw = newSpan(ages, days, prev), st = staySpan(ages, days, prev, today);
  const since = nw.jetzt === null ? newSince(ages, today) : null;
  const kurz = (d.kurzlinks || []).filter((r) => filter.system === 'alle' || r.system === filter.system);
  const reach = { jetzt: sumDays(kurz, days), vorher: sumDays(kurz, prev) };
  const noAges = !ages.length;
  const ta = trend(a.jetzt, a.vorher, 'prozent');
  if (a.vorher !== null && ta.art !== 'keiner') ta.text += ' (' + num1(a.vorher) + ')';
  const tb = since ? { art: 'keiner', pfeil: '', text: 'seit ' + short(since.seit) } : trend(nw.jetzt, nw.vorher, 'prozent');
  if (!since && nw.vorher !== null && tb.art !== 'keiner') tb.text += ' (' + int(nw.vorher) + ')';
  const tr = trend(reach.jetzt, reach.vorher, 'prozent');
  if (tr.art !== 'keiner') tr.text += ' (' + int(reach.vorher) + ')';
  const newN = since ? since.n : nw.jetzt;
  tiles(b, [
    tile('Nutzen es Leute?', a.jetzt === null ? NONE : num1(a.jetzt), ta,
      a.jetzt === null ? 'Im Zeitraum hat sich noch keine Installation gemeldet.'
        : 'Im Schnitt war VerseKit an einem Tag auf ' + num1(a.jetzt) + ' Rechnern an, gerechnet über den ganzen Zeitraum, ' + spanText(days) + '.'),
    tile('Kommen neue dazu?', newN === null ? NONE : int(newN), tb,
      newN === null ? 'Noch keine Zahl.' : int(newN) + (newN === 1 ? ' Installation hat ' : ' Installationen haben ')
        + 'VerseKit ' + (since ? 'seit ' + short(since.seit) : 'im Zeitraum') + ' zum ersten Mal gestartet.', noAges ? 'ab VerseKit 5.2' : ''),
    comebackTile(d, days, ages, st, noAges),
    tile('Reichweite', int(reach.jetzt), tr,
      int(reach.jetzt) + ' Downloads über die Webseite im Zeitraum. Das sind neue Leute, Auto-Updates zählen hier nicht.'),
  ]);

  userLine(b, d);

  // Tageskurve des Zeitraums, darunter gestrichelt der Vorzeitraum.
  const cur = days.map((t) => perDay[t] || 0), before = prev.map((t) => perDay[t] || 0);
  lineChart(b, days, [
    { name: 'aktiv je Tag', color: C_ALL, values: cur, fill: true, width: 2.5 },
    { name: 'Vorzeitraum', color: C_PREV, dash: true, values: before, dates: prev }],
    'Aktive Installationen je Tag, gestrichelt der Vorzeitraum', { marks: marksIn(days) });
  if (filterOn()) b.appendChild($('p', { class: 'hinweis', text: 'Gefiltert: ' + filterText() + '. Neue, Bleiben und verschiedene Nutzer gelten für alle, die sind nicht mit System und Version verknüpft.' }));

  const m = mehr(b, 'Mehr dazu: Wochenkurve, heute, bester Tag, Downloads gesamt');
  const weeks = weeklyActive(sums, today);
  if (weeks.length) {
    const weekOf = (day) => weeks.findIndex((w) => w.ab <= day && day <= dayBefore(w.ab, -6));
    const wm = releaseMarks(d.downloads || [], d.bestand || []).map((r) => ({ i: weekOf(r.am), name: r.tag })).filter((x) => x.i >= 0);
    lineChart(m, weeks.map((w) => w.ab), [
      { name: 'Schnitt je Tag', color: C_ALL, values: weeks.map((w) => w.schnitt), fill: true, width: 2.5, fmt: num1 }],
      'Aktive Nutzer je Woche, mit Markierungen der Versionen',
      { marks: wm, when: (i) => 'Woche ab ' + short(weeks[i].ab) + (weeks[i].tage < 7 ? ' (' + dayWord(weeks[i].tage) + ')' : '') });
  }
  const full = days;
  const peak = Math.max(0, ...full.map((t) => perDay[t] || 0));
  const peakDay = full.find((t) => (perDay[t] || 0) === peak);
  const dlNow = (d.downloads || []).reduce((x, r) => x + r.windows + r.linux, 0);
  const lastV = (d.verlauf || [])[(d.verlauf || []).length - 1];
  const kpi = (v, l) => $('div', { class: 'kpi' }, [$('div', { class: 'v', text: String(v) }), $('div', { class: 'l', text: l })]);
  m.appendChild($('div', { class: 'winkel datenblatt' }, [$('div', { class: 'zellen' }, [$('div', { class: 'kpis vier neben' }, [
    kpi(int(perDay[today] || 0), 'aktiv heute bisher'),
    kpi(int(perDay[dayBefore(today, 1)] || 0), 'aktiv gestern'),
    kpi(int(peak), 'bester Tag im Zeitraum' + (peak && peakDay ? ' (' + short(peakDay) + ')' : '')),
    kpi(int(lastV ? Math.max(lastV.je_gesehen, dlNow) : dlNow), 'Downloads gesamt (mit gelöschten, mit Updates)')])])]));
  m.appendChild(erklaerung('Aktiv = hat sich an dem Tag gemeldet (UTC), jede Installation höchstens einmal am Tag, ohne Kennung. Wer die Meldung abschaltet, fehlt. Der Zeitraum endet gestern, weil heute noch nicht zu Ende ist. Pfeil = Zeitraum gegen den gleich langen Zeitraum davor, in Klammern dessen Wert. Neue und Bleiben erst ab VerseKit 5.2: Neu = Alter 0. Bleiben = von den Neuen der letzten Starttage, deren Woche 2 schon vorbei ist (so viele Starttage wie der Zeitraum lang ist, davor der gleich lange Abschnitt), wie viele in Woche 2 (Tag 7 bis 13 nach dem Start) mindestens einmal wieder gemeldet haben; klein daneben die strengere Zahl „genau am Tag 7“. Zahlen für Bleiben gibt es erst, wenn die Zähler laufen (Hochladen der neuen Fassung) und Woche 2 ganz danach liegt. Verschiedene Nutzer ab 5.9: jede Meldung schickt, wie viele Tage seit ihrer letzten vergangen sind; ist das länger als die Tage seit Beginn des Fensters, ist es die erste dieser Installation im Fenster. Reichweite zählt nur Downloads über xharig.com/windows und /linux.'));
}

// 2. Welche Funktionen tragen?
function features(d, days, prev) {
  const b = block('Welche Funktionen tragen?', 'funktionen');
  const fn = d.funktionen_nutzer || [], grp = d.meldungen_gruppe || [];
  const now = featureShares(fn, grp, days), before = featureShares(fn, grp, prev);
  if (!now.basis) {
    b.appendChild($('div', { class: 'empty', text: 'Noch keine Daten. Die Anteile je Funktion zählt der Worker ab der Fassung, die sie kennt; ältere VerseKit-Fassungen zählen dann sofort mit.' }));
    notLinked(b);
    return;
  }
  const keys = Object.keys(FEATURES).sort((x, y) => ((now.je[y] || {}).anteil || 0) - ((now.je[x] || {}).anteil || 0));
  const best = keys[0];
  b.appendChild($('p', { class: 'was gross' }, [$('strong', { text: 'Was heißt das? ' }), document.createTextNode(
    'In ' + pct0((now.je[best] || { anteil: 0 }).anteil || 0) + ' der Tagesmeldungen kam „' + FEATURES[best]
    + '“ vor: Von den Installationen, die an einem Tag laufen, nutzt im Schnitt so ein Anteil die Funktion. Je länger der Balken, desto mehr brauchen sie. Klick auf eine Zeile zeigt ihren Wochenverlauf.')]));
  // Die Zahlen je Funktion gibt es erst ab einem bestimmten Tag: sagen, welche Tage wirklich zählen.
  if (!now.voll) b.appendChild($('p', { class: 'nichtverknuepft', text: 'Gezählt wird erst seit ' + short(now.ab) + ' (' + now.tage + ' von '
    + days.length + ' Tagen des Zeitraums): Davor gab es diese Zahlen noch nicht. Die Anteile gelten für diese Tage.' }));
  if (now.voll && !before.voll) b.appendChild($('p', { class: 'hinweis', text: 'Der Vorzeitraum ist noch nicht ganz gezählt, darum gibt es hier keinen Vergleich.' }));
  const wrap = $('div', { class: 'zwei-spalten' });
  const list = $('div', { class: 'liste funktionsliste' });
  for (const k of keys) {
    const x = now.je[k] || { n: 0, anteil: 0 }, y = before.je[k];
    const tr = trend(x.anteil || 0, before.voll && before.basis ? (y ? y.anteil : 0) : null, 'punkte');
    const fill = $('div', { class: 'fill' }); fill.style.width = ((x.anteil || 0) * 100).toFixed(1) + '%';
    const trendEl = $('span', { class: 'trend ' + tr.art }, tr.pfeil ? [$('span', { class: 'pfeil', 'aria-hidden': 'true', text: tr.pfeil }),
      document.createTextNode(tr.text.replace(' zum Vorzeitraum', ''))] : [document.createTextNode(tr.text)]);
    const head = $('button', { type: 'button', class: 'bar zeile', 'aria-expanded': 'false', title: int(x.n) + ' von ' + int(now.basis) + ' Meldungen' }, [
      $('span', { class: 'nm', text: FEATURES[k] }), $('div', { class: 'track' }, [fill]),
      $('span', { class: 'n' }, [document.createTextNode(pct0(x.anteil || 0) + ' '), trendEl])]);
    const detail = $('div', { class: 'verlauf' });
    detail.hidden = true;
    let drawn = false;
    head.addEventListener('click', () => {
      const open = detail.hidden;
      detail.hidden = !open; head.setAttribute('aria-expanded', String(open));
      if (open && !drawn) {
        drawn = true;
        const w = featureWeekly(fn, grp, k, today);
        if (w.length < 2) detail.appendChild($('p', { class: 'hinweis', text: 'Noch zu wenige Wochen für einen Verlauf.' }));
        else lineChart(detail, w.map((r) => r.ab), [{ name: FEATURES[k], color: C_ALL, width: 2.5,
          values: w.map((r) => (r.anteil === null ? null : Math.round(r.anteil * 1000) / 10)), fmt: (v) => num1(v) + ' %' }],
          'Wochenverlauf ' + FEATURES[k], { top: 100, yfmt: (v) => v + ' %', when: (i) => 'Woche ab ' + short(w[i].ab) });
      }
      redraw();
    });
    list.appendChild(head); list.appendChild(detail);
  }
  wrap.appendChild(list);

  // Bleiber gegen Neue: Anteil bei treu gegen neu; Gruppen unter MIN_GROUP Meldungen nicht zeigen.
  const side = $('div', { class: 'bleiber' });
  side.appendChild($('h3', { text: 'Was nutzen die, die bleiben?' }));
  const gb = (g) => now.gruppen[g] || 0;
  const cell = (k, g) => {
    if (gb(g) < MIN_GROUP) return $('td', { class: 'num leise', text: NONE, title: 'weniger als ' + MIN_GROUP + ' Meldungen' });
    const x = now.je[k];
    return $('td', { class: 'num', text: pct0(x && x.gruppen[g] ? x.gruppen[g] / gb(g) : 0) });
  };
  side.appendChild($('div', { class: 'scroll' }, [$('table', { class: 'tab' }, [
    $('thead', {}, [$('tr', {}, [$('th', { text: 'Funktion' }),
      $('th', {}, [document.createTextNode('Neue'), $('small', { text: 'bis 6 Tage, ' + int(gb('neu')) })]),
      $('th', {}, [document.createTextNode('Treue'), $('small', { text: 'ab 30 Tagen, ' + int(gb('treu')) })])])]),
    $('tbody', {}, keys.map((k) => $('tr', {}, [$('td', { text: FEATURES[k] }), cell(k, 'neu'), cell(k, 'treu')])))])]));
  side.appendChild($('p', { class: 'was' }, [$('strong', { text: 'Was heißt das? ' }), document.createTextNode(
    'Was Treue deutlich öfter nutzen als Neue, hält die Leute. Was Neue oft probieren und Treue kaum noch, überzeugt nicht auf Dauer. Gruppen unter ' + MIN_GROUP + ' Meldungen bleiben leer.')]));
  wrap.appendChild(side);
  b.appendChild(wrap);
  notLinked(b);
  b.appendChild(erklaerung('Anteil = Meldungen, die die Funktion genutzt haben, geteilt durch alle Meldungen im Zeitraum (ein Schnitt über Tage, keine Personenzahl). Genutzt = eine ihrer Seiten auf einem anderen Weg als beim Programmstart geöffnet, oder eine ihrer Handlungen oder Ereignisse (etwa Overlay eingeblendet) kam vor. Ereignisse kennt erst VerseKit 5.9; ältere Fassungen zählen nur über Seiten und Handlungen, Overlay und Stream Deck wirken bei ihnen also seltener. Pfeil = Unterschied zum Vorzeitraum in Prozentpunkten. Neue = Installationen bis 6 Tage, Treue = ab 30 Tagen; die Altersgruppe ist die einzige Verknüpfung.'));
}

// 3. Bleiben sie?
function staying(d, days) {
  const b = block('Bleiben sie?', 'bleiben');
  const rows = cohortTable(d.alter || [], days, today);
  if (!rows.length) { b.appendChild($('div', { class: 'empty', text: 'Noch keine Daten (ab VerseKit 5.2).' })); notLinked(b); return; }
  // Monat 2 (Alter 30 bis 59) kennt nur Fassungen ab 5.10.0; es zählt erst, wenn fast alle Meldungen von ihnen kommen.
  const modern = modernSince(d.tage || [], today, '5.10.0-rc0', 0.95);
  const back = comebackTable(d.rueckkehr || [], d.alter || [], d.rueckkehr_ab || null, days, today, modern);
  const backOf = {};
  for (const r of back) backOf[r.ab] = r;
  const best = back.find((r) => r.w2 && r.w2.anteil !== null && !r.w2.teil);
  const open = d.rueckkehr_ab ? dayBefore(d.rueckkehr_ab, -7) : null;
  const lead = best
    ? 'Von den ' + int(best.w2.neu) + ' Neuen der Woche ab ' + short(best.ab) + ' kamen ' + pct0(best.w2.anteil) + ' in Woche 2 (Tag 7 bis 13 nach dem Start) mindestens einmal wieder.'
    : 'Kam in Woche 2 wieder: noch nicht berechenbar' + (open ? ' (ab ' + short(open) + ')' : '') + ', weil die Zähler dafür erst mit der neuen Fassung der Übersicht mitlaufen und Woche 2 ganz danach liegen muss.';
  b.appendChild($('p', { class: 'was gross' }, [$('strong', { text: 'Was heißt das? ' }), document.createTextNode(lead
    + ' Je höher die Zahlen nach rechts bleiben, desto besser hält VerseKit die Leute.')]));
  const cell = (x) => {
    if (!x) return $('td', { class: 'num leise', text: 'offen', title: 'Dieses Fenster ist noch nicht ganz vorbei oder liegt vor dem Beginn der Zähler.' });
    if (x.anteil === null) return $('td', { class: 'num leise', text: 'unklar', title: 'Bei zu vielen Meldungen im Fenster fehlt die Angabe, wann die letzte war (Fassungen vor 5.8.2).' });
    return $('td', { class: 'num', title: int(x.n) + ' von ' + int(x.neu) + ' Neuen kamen im Fenster wieder' + (x.teil ? ', nur ' + dayWord(x.tage) + ' von ' + dayWord(x.von) + ' der Woche zählbar' : '') },
      [document.createTextNode(pct0(x.anteil) + (x.teil ? '*' : ''))]);
  };
  const exact = (x) => {
    if (!x) return $('td', { class: 'num leise', text: 'offen', title: 'Dieser Tag ist noch nicht erreicht.' });
    return $('td', { class: 'num leise', title: int(x.n) + ' von ' + int(x.neu) + ' Neuen genau an dem Tag wieder aktiv' + (x.teil ? ', nur ein Teil der Woche ist schon so weit' : '') },
      [document.createTextNode(pct0(x.anteil) + (x.teil ? '*' : ''))]);
  };
  const body = rows.map((r) => { const bk = backOf[r.ab] || {}; return $('tr', {}, [$('td', { text: 'ab ' + short(r.ab) }), $('td', { class: 'num', text: int(r.neu) }),
    cell(bk.w1 || null), cell(bk.w2 || null),
    modern === null ? $('td', { class: 'num leise', text: 'ab 5.10.0', title: 'Monat 2 zählt nur Meldungen ab VerseKit 5.10.0, das Alter bis 60 Tage meldet. Es gibt noch nicht genug davon.' }) : cell(bk.m2 || null),
    exact(r.schritte[1]), exact(r.schritte[7]), exact(r.schritte[30])]); });
  b.appendChild($('div', { class: 'scroll' }, [$('table', { class: 'tab kohorten' }, [
    $('thead', {}, [$('tr', {}, ['Startwoche', 'Neue', 'Woche 1 (Tag 1 bis 6)', 'Woche 2 (Tag 7 bis 13)', 'Monat 2 (Tag 30 bis 59)',
      'genau am Tag 1', 'genau am Tag 7', 'genau am Tag 30'].map((t) => $('th', { text: t })))]),
    $('tbody', {}, body)])]));
  // Sichtbar, nicht nur zugeklappt: was offen, unklar und das Sternchen heißen.
  const partial = back.some((r) => [r.w1, r.w2, r.m2].some((x) => x && x.teil)) || rows.some((r) => [1, 7, 30].some((k) => r.schritte[k] && r.schritte[k].teil));
  b.appendChild($('p', { class: 'hinweis', text: 'offen = das Fenster ist noch nicht ganz vorbei oder liegt vor dem Beginn der Zähler'
    + (open ? ' (' + short(d.rueckkehr_ab) + ')' : '') + '. unklar = bei zu vielen Meldungen fehlt die Angabe, wann die letzte war.'
    + (partial ? ' * = erst ein Teil der Woche ist so weit: gezählt sind nur die Neuen der Starttage, deren Fenster schon vorbei ist. Bei wenigen Neuen schwankt die Zahl stark; wie viele es sind, steht beim Überfahren.' : '') }));
  notLinked(b);
  b.appendChild(erklaerung('Je Startwoche (Montag bis Sonntag): wie viele Installationen neu waren (Alter 0) und welcher Anteil davon in Woche 1 (Tag 1 bis 6) oder Woche 2 (Tag 7 bis 13 nach dem Start) mindestens einmal wieder gemeldet hat, jede Installation nur einmal gezählt. Das ist die Hauptzahl, weil nicht jeder täglich spielt. Gerechnet wird beim Eingang der Meldung: eine Meldung mit Alter k und Pause p (Tage seit der letzten Meldung) ist die erste im Fenster, wenn k minus p vor dem Fenster liegt. Gespeichert wird nur dieser Zähler je Starttag, keine Kennung. Die Zähler laufen erst ab dem Hochladen der neuen Fassung und brauchen Fassungen ab 5.8.2 (die Pause). Monat 2 (Tag 30 bis 59) zählt nur Meldungen ab VerseKit 5.10.0, denn erst diese Fassung meldet das Alter bis 60 (ältere bis 31); bis fast alle Meldungen von ihr kommen, steht dort „ab 5.10.0“, und wer noch älter meldet, fehlt in der Zahl. Die kleinen Spalten rechts sind die alte, strengere Zahl: wie viele genau am Tag 1, 7 oder 30 gemeldet haben; wer am Tag 6 und 9 spielt, fehlt dort.'));
}

// 4. Wo stolpern sie?
function stumbling(d, days) {
  const b = block('Wo stolpern sie?', 'stolpern');
  const list = stumbles({ fehlgriffe: d.seiten_fehlgriffe, handlungen: d.seiten_handlungen, klicks: d.seiten_klicks, einrichtung: d.einrichtung },
    days, { seite: pageName, alias, schritt: (k) => SETUP_STEPS[k] || k, schritte: Object.keys(SETUP_STEPS) }, 5);
  if (!list.length) b.appendChild($('div', { class: 'empty', text: 'Nichts Auffälliges im Zeitraum.' }));
  else {
    b.appendChild($('p', { class: 'was gross' }, [$('strong', { text: 'Was heißt das? ' }),
      document.createTextNode('Die fünf größten Hürden im Zeitraum, die größte zuerst. Hier lohnt sich ein besserer Name, ein kürzerer Weg oder ein Hinweis.')]));
    b.appendChild($('ol', { class: 'stolper' }, list.map((x) => $('li', {}, [$('strong', { text: x.titel }), $('span', { text: x.detail })]))));
  }
  notLinked(b);
  b.appendChild(erklaerung('Fehlgriff = Seite nach weniger als 3 Sekunden wieder verlassen, danach auf einer anderen geblieben. Suche ohne Treffer = nur die Anzahl, nie das Suchwort. Schwer zu finden = Seite erst nach 4 oder mehr Klicks erreicht. Einrichtung (ab 5.8.2) = Meldungen von Installationen bis 7 Tage alt, die einen Schritt noch nicht geschafft haben; jede Installation meldet sich in der Zeit bis zu einmal am Tag.'));
}

// 5. Kommen Updates an?
function updates(d, days, rows, marks, marksIn) {
  const b = block('Kommen Updates an?', 'updates');
  const ad = adoption(rows, marks, days);
  const reached = daysToShare(rows, marks, today, 0.8);
  const typical = median(reached.filter((x) => x.tage !== null).slice(0, 5).map((x) => x.tage));
  const newest = reached[0];
  const k1 = tile('Wie schnell?', typical === null ? NONE : int(typical) + (typical === 1 ? ' Tag' : ' Tage'), null,
    typical === null ? 'Noch keine Version hat im geladenen Zeitraum 80 % erreicht. Ein längerer Zeitraum zeigt mehr.'
      : 'So lange dauert es meist, bis 80 % der Aktiven auf einer neuen Fassung sind (Median der letzten Versionen).');
  const k2 = tile('Neueste Fassung', newest ? newest.tag : NONE, null, newest
    ? (newest.jetzt === null ? 'Gestern kam keine Meldung.' : 'Gestern liefen ' + pct0(newest.jetzt) + ' der Aktiven auf ' + newest.tag + ' oder neuer'
      + (newest.tage !== null ? ', 80 % waren nach ' + newest.tage + (newest.tage === 1 ? ' Tag' : ' Tagen') + ' erreicht.' : ', seit ' + short(newest.am) + '.'))
    : 'Im Zeitraum kam keine fertige Version heraus.');
  tiles(b, [k1, k2], 'zwei');
  if (ad.some((x) => x.anteil !== null)) {
    lineChart(b, days, [{ name: 'auf der neuesten Fassung', color: C_ALL, width: 2.5,
      values: ad.map((x) => (x.anteil === null ? null : Math.round(x.anteil * 1000) / 10)),
      fmt: (v) => num1(v) + ' %' }], 'Update-Annahme: Anteil der Aktiven auf der jeweils neuesten fertigen Version',
      { top: 100, yfmt: (v) => v + ' %', marks: marksIn(days), when: (i) => short(days[i]) + (ad[i].version ? ' (neueste ' + ad[i].version + ')' : '') });
  }
  // Downloads je Tag aus dem Mitschreiben, mit den Versionen als Markierung.
  const vl = d.verlauf || [];
  const perDl = {};
  for (let i = 1; i < vl.length; i++) perDl[vl[i].tag] = Math.max(0, vl[i].je_gesehen - vl[i - 1].je_gesehen);
  const m = mehr(b, 'Downloads je Tag mit den Versionen');
  if (vl.length < 2) m.appendChild($('div', { class: 'empty', text: 'Noch zu wenig Messungen. Der Worker schreibt stündlich mit.' }));
  else lineChart(m, days, [{ name: 'Downloads', color: C_ALL, values: days.map((t) => perDl[t] || 0), fill: true, width: 2.5 }],
    'Downloads je Tag, mit Markierungen der Versionen', { marks: marksIn(days) });
  if (filter.version !== 'alle') b.appendChild($('p', { class: 'nichtverknuepft', text: 'Der Filter Version greift hier nicht sinnvoll: gezeigt wird, wie viele auf die neueste Fassung wechseln. Plattform wirkt.' }));
  b.appendChild(erklaerung('Update-Annahme = je Tag der Anteil der Aktiven, die auf der neuesten fertigen Version (oder neuer) laufen, die an dem Tag schon draußen war. Wie schnell = je Version die Tage vom Erscheinen bis 80 %, davon der Median der letzten fünf; gerechnet nur mit Versionen, deren Erscheinungstag in den geladenen Tagen liegt (Zeitraum plus Vorzeitraum). Downloads je Tag = Zuwachs aller GitHub-Downloads samt Auto-Updates, stündlich mitgeschrieben.'));
}

// 6. Wer nutzt VerseKit, woher kommen Neue?
function who(d, days, inSpan, allDay, rows) {
  const b = block('Wer nutzt VerseKit, woher kommen Neue?', 'wer');
  // Merkmale sind nicht mit System und Version verknüpft: Grundmenge sind alle Meldungen.
  const base = days.reduce((x, t) => x + (allDay[t] || 0), 0);
  const share = (trait) => { const m = {};
    for (const r of d.merkmale) if (r.merkmal === trait && inSpan.has(r.tag)) m[r.wert] = (m[r.wert] || 0) + r.n;
    return Object.entries(m).sort((x, y) => y[1] - x[1]); };
  const pct = (v) => (base ? Math.round((v / base) * 100) + ' %' : NONE);
  const sys = { Windows: 0, Linux: 0 };
  for (const r of d.tage) if (inSpan.has(r.tag)) sys[r.system === 'linux' ? 'Linux' : 'Windows'] += r.n;
  const sysBase = sys.Windows + sys.Linux;
  const ui = share('ui'), trRows = share('tr');
  const trBase = trRows.reduce((x, r) => x + r[1], 0);
  const trPct = (v) => (trBase ? Math.round((v / trBase) * 100) + ' %' : NONE);
  tiles(b, [
    tile('Wie viele auf Linux?', sysBase ? pct0(sys.Linux / sysBase) : NONE, null,
      sysBase ? pct0(sys.Linux / sysBase) + ' der Meldungen kommen von Linux, ' + pct0(sys.Windows / sysBase) + ' von Windows.' : 'Noch keine Meldungen.'),
    tile(ui.length ? 'Wie viele auf ' + langName(ui[0][0]) + '?' : 'Welche Sprache?', ui.length ? pct(ui[0][1]) : NONE, null,
      ui.length ? pct(ui[0][1]) + ' nutzen VerseKit auf ' + langName(ui[0][0]) + '.' : 'Noch keine Daten.'),
    tile('Welche Übersetzung?', trRows.length ? trPct(trRows[0][1]) : NONE, null,
      trRows.length ? 'Am häufigsten gewählt: ' + trName(trRows[0][0]) + ' (' + trPct(trRows[0][1]) + ' derer, die eine Übersetzung melden).' : 'Noch keine Daten (ab 5.5.0).'),
  ], 'drei');
  b.appendChild($('p', { class: 'hinweis', text: 'Sprache und Übersetzung lassen sich nicht filtern: Sie werden getrennt von System und Version gezählt, damit kleine Gruppen nicht erkennbar werden.' }));

  const m = mehr(b, 'Mehr: Spielsprache, Module, Einstellungen, Kacheln, Übersetzungen');
  const sub = (title, rowsX, fmt) => { const c = $('div', { class: 'teil' }); c.appendChild($('h3', { text: title })); bars(c, rowsX, fmt); m.appendChild(c); };
  sub('Sprache der Oberfläche', ui.map(([c, v]) => [langName(c), v]), pct);
  sub('Sprache des Spiels', share('game').map(([c, v]) => [langName(c), v]), pct);
  sub('Übersetzung (ab 5.5.0)', trRows.map(([c, v]) => [trName(c), v]), trPct);
  const mods = Object.fromEntries(share('mod'));
  sub('Module an', [...Object.keys(NAMES.mod).map((c) => [NAMES.mod[c], mods[c] || 0]),
    ...Object.keys(mods).filter((c) => !NAMES.mod[c]).map((c) => [c, mods[c]])], pct);
  const yes = (k) => (share(k).find((x) => x[0] === 'ja') || [0, 0])[1];
  sub('Einstellungen', [['Testversionen an', yes('rc')], ['Autostart an', yes('autostart')], ['Auto-Update an', yes('update')],
    ...share('overlay').map(([c, v]) => ['Overlay ' + (NAMES.overlay[c] || c), v]),
    ...share('ansicht').map(([c, v]) => ['Ansicht ' + c, v])], pct);
  const off = Object.fromEntries(share('kachel_aus'));
  sub('Ausgeblendete Kacheln der Startseite', Object.keys(TILES).map((k) => [TILES[k], off[k] || 0]), pct);

  // Herkunft: Kanäle des Zeitraums mit Downloads und Besuchen.
  const h = $('div', { class: 'teil' });
  h.appendChild($('h3', { text: 'Woher kommen Neue?' }));
  const origin = channelList(d.kanaele || [], d.besuche || [], d.kurzlinks || [], days);
  const dlWord = (v) => int(v) + (v === 1 ? ' Download' : ' Downloads');
  bars(h, origin.map((r) => [r.kanal === null ? 'ohne Kennzeichen' : r.kanal, r.downloads, r.besuche]),
    (v, visits) => dlWord(v) + (visits === null ? '' : ' · ' + int(visits) + (visits === 1 ? ' Besuch' : ' Besuche')));
  h.appendChild(erklaerung('Downloads = über xharig.com/windows und /linux, Besuche = Aufrufe von versekit.xharig.com mit demselben Kennzeichen (?ref=). Ohne Kennzeichen = Downloads ohne ?ref=; Besuche ohne Kennzeichen werden nicht gezählt. Roboter zählen nicht. Je Tag zählen höchstens 30 verschiedene Kanäle einzeln, weitere neue Namen stehen unter sonstige.'));
  b.appendChild(h);

  // Länder, klein: Nutzer je Tag (mit Filter) und Downloads über die Kurzlinks.
  const lands = {};
  const row = (c) => (lands[c] = lands[c] || { users: 0, dl: 0 });
  for (const r of rows) if (inSpan.has(r.tag)) row(r.land).users += r.n;
  for (const r of (d.kurzlinks || [])) if (inSpan.has(r.tag) && (filter.system === 'alle' || r.system === filter.system)) row(r.land).dl += r.n;
  const entries = Object.entries(lands).sort((x, y) => (y[1].users - x[1].users) || (y[1].dl - x[1].dl));
  const lc = mehr(b, 'Länder (' + entries.length + ')');
  if (!entries.length) lc.appendChild($('div', { class: 'empty', text: 'Noch keine Daten.' }));
  else {
    const userSum = entries.reduce((x, e) => x + e[1].users, 0);
    lc.appendChild($('div', { class: 'scroll' }, [$('table', { class: 'tab klein' }, [
      $('thead', {}, [$('tr', {}, [$('th', { text: 'Land' }), $('th', { text: 'Nutzer je Tag' }), $('th', { text: 'Anteil' }), $('th', { text: 'Downloads' })])]),
      $('tbody', {}, entries.map(([c, x]) => $('tr', {}, [$('td', { text: landName(c) }),
        $('td', { class: 'num', text: num1(x.users / days.length) }),
        $('td', { class: 'num', text: userSum ? pct0(x.users / userSum) : NONE }),
        $('td', { class: 'num', text: int(x.dl) })])))])]));
    lc.appendChild($('p', { class: 'hinweis', text: 'Land = das Kürzel, das Cloudflare aus der Anfrage ableitet. Downloads hier nur über die Kurzlinks; direkt bei GitHub und per Auto-Update verrät GitHub kein Land.' }));
  }
}

// ------------------------------------------------------------ Rohdaten

function raw(d, days, inSpan) {
  const main = document.getElementById('daten');
  const head = $('section', { class: 'block rohdaten-kopf' });
  let open = false;
  try { open = localStorage.getItem('rohdaten') === '1'; } catch (e) { open = false; }
  const btn = $('button', { type: 'button', class: 'faltet', 'aria-expanded': String(open), 'aria-controls': 'rohdaten' }, [
    $('span', { class: 't', text: 'Rohdaten' }),
    $('span', { class: 'z', text: 'Downloads je Version, Versionen, Seiten, Wege, Klicks, Fehlgriffe, Suche, Handlungen, Ereignisse, Fensterdauer' }),
    chevron()]);
  head.appendChild($('h2', { class: 'mitfalt' }, [btn]));
  main.appendChild(head);
  const box = $('div', { class: 'rohdaten', id: 'rohdaten' });
  box.hidden = !open;
  main.appendChild(box);
  btn.addEventListener('click', () => {
    const o = box.hidden;
    box.hidden = !o; btn.setAttribute('aria-expanded', String(o));
    try { localStorage.setItem('rohdaten', o ? '1' : '0'); } catch (e) { /* nur bequem */ }
    if (o) redraw();
  });
  target = box;
  versionBlock(d);
  // Meldungen je Version, die größte zuerst. Der Anteil zählt Meldungen über alle Tage des Zeitraums:
  // eine Version, die erst vor wenigen Tagen erschien, kann nur diese wenigen Tage tragen.
  // Darum steht daneben, seit wann sie draußen ist, und ihr Anteil in den letzten 7 Tagen.
  const vs = versionShares(d.tage, days, lastDays(today, 7), releaseMarks(d.downloads || [], d.bestand || []));
  const vc = card('Meldungen je Version', 'halb');
  bars(vc, vs.map((v) => [v.version + (v.seit ? ' · seit ' + short(v.seit) : ''), v.n, v]),
    (n, v) => (v.anteil === null ? NONE : pct0(v.anteil)) + (days.length > 7 && v.anteil7 !== null ? ' · letzte 7 Tage ' + pct0(v.anteil7) : ''));
  vc.appendChild($('p', { class: 'hinweis', text: 'Anteil an allen Meldungen im Zeitraum. Eine neue Version hat weniger Tage und kommt darum auf weniger, als heute auf ihr laufen; das zeigt der Anteil der letzten 7 Tage und der Block „Kommen Updates an?“.' }));
  pageBlocks(d, inSpan);
  const sumBy = (list, key) => { const m = {}; for (const r of list || []) if (inSpan.has(r.tag)) m[r[key]] = (m[r[key]] || 0) + r.n; return m; };
  const ev = sumBy(d.ereignisse, 'ereignis');
  const ec = card('Ereignisse (Zeitraum, ab 5.8.2)', 'halb');
  bars(ec, Object.keys(EVENTS).map((k) => [EVENTS[k], ev[k] || 0]), (v) => int(v));
  const fw = sumBy(d.fenster, 'stufe');
  const fc = card('Wie lange das Fenster offen bleibt (Zeitraum, ab 5.8.2)', 'halb');
  bars(fc, Object.keys(WINDOW_STEPS).map((k) => [WINDOW_STEPS[k], fw[k] || 0]), (v) => int(v) + ' mal');
}

// Downloads je Version: Windows und Linux in eigener Farbe; je Reihe (5.5, 5.4 …)
// eine Zeile mit der Summe, auf Klick ihre Versionen. Alles vor 5.0 ist eine Reihe.
function versionBlock(d) {
  const current = new Set(d.downloads.map((r) => r.tag));
  const newest = d.downloads.filter((r) => !r.vorab)
    .reduce((x, r) => (!x || String(r.am).localeCompare(String(x.am)) > 0 ? r : x), null);
  const gone = (d.bestand || []).filter((x) => !x.vorab && x.gesamt > 0 && !current.has(x.version))
    .map((x) => ({ tag: x.version, am: x.veroeffentlicht || x.zuletzt, windows: x.windows, linux: x.linux, gesamt: x.gesamt, weg: true }));
  const rel = d.downloads.filter((r) => !r.vorab && (r.windows + r.linux > 0 || r === newest))
    .map((r) => ({ ...r, gesamt: r.windows + r.linux })).concat(gone)
    .sort((x, y) => String(y.am).localeCompare(String(x.am)));
  const series = (tag) => { const p = String(tag).replace(/^v/, '').split('.');
    const major = parseInt(p[0], 10), minor = parseInt(p[1], 10);
    return major >= 5 && minor >= 0 ? major + '.' + minor : 'vor 5.0'; };
  const groups = [];
  for (const r of rel) {
    const key = series(r.tag);
    let g = groups.find((x) => x.key === key);
    if (!g) { g = { key, rows: [], windows: 0, linux: 0, gesamt: 0 }; groups.push(g); }
    g.rows.push(r); g.windows += r.windows; g.linux += r.linux; g.gesamt += r.gesamt;
  }
  groups.sort((x, y) => (x.key === 'vor 5.0') - (y.key === 'vor 5.0'));
  const c = card('Downloads je Version (neueste zuerst)', 'halb');
  const dlMax = Math.max(1, ...groups.map((g) => g.gesamt), ...rel.map((r) => r.gesamt));
  const list = $('div', { class: 'liste versionen' });
  const bar = (label, r, inner) => {
    const seg = (n, color) => { const f = $('div', { class: 'fill' }); f.style.width = ((n / dlMax) * 100).toFixed(1) + '%'; f.style.background = color; return f; };
    const rest = Math.max(0, r.gesamt - r.windows - r.linux);
    const split = r.windows + r.linux > 0 ? '  (' + r.windows + ' Windows · ' + r.linux + ' Linux)' : '';
    const line = $('div', { class: 'bar' }, [$('span', { text: label }),
      $('div', { class: 'track stack' }, [seg(r.windows, C_WIN), seg(r.linux, C_LIN), seg(rest, 'var(--leise)')]),
      $('span', { class: 'n', text: r.gesamt + split })]);
    if (inner) line.style.paddingLeft = '1.4em';
    return line;
  };
  const single = (r, inner) => bar(r.tag + ' · ' + short(String(r.am)) + (r.weg ? ' · gelöscht' : ''), r, inner);
  if (rel.length) list.appendChild(single(rel[0], false));
  for (const g of groups) {
    const label = (o) => (o ? '▾ ' : '▸ ') + g.key + ' · ' + g.rows.length + (g.rows.length === 1 ? ' Version' : ' Versionen');
    const head = bar(label(false), g, false);
    head.setAttribute('role', 'button'); head.setAttribute('tabindex', '0'); head.setAttribute('aria-expanded', 'false');
    head.style.cursor = 'pointer';
    const kids = g.rows.map((r) => { const l = single(r, true); l.hidden = true; return l; });
    const toggle = () => {
      const now = head.getAttribute('aria-expanded') !== 'true';
      head.setAttribute('aria-expanded', String(now));
      head.firstChild.textContent = label(now);
      for (const k of kids) k.hidden = !now;
    };
    head.addEventListener('click', toggle);
    head.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); toggle(); } });
    list.appendChild(head);
    for (const k of kids) list.appendChild(k);
  }
  c.appendChild(list);
  if (!rel.length) c.appendChild($('div', { class: 'empty', text: 'Noch keine Daten.' }));
  c.appendChild(legend([{ name: 'Windows', color: C_WIN }, { name: 'Linux', color: C_LIN }]));
  if (d.downloads_stand) {
    const at = new Date(d.downloads_stand).toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' });
    c.appendChild($('p', { class: 'hinweis', text: d.downloads_alt
      ? 'GitHub antwortet gerade nicht. Das sind die Zahlen von ' + at + ' Uhr.' : 'Zahlen von GitHub, Stand ' + at + ' Uhr.' }));
  } else if (d.downloads_alt) {
    c.appendChild($('p', { class: 'hinweis', text: 'GitHub antwortet gerade nicht. Es gibt noch keine gespeicherten Zahlen.' }));
  }
}

function pageBlocks(d, inSpan) {
  const sum = (rows, key) => { const m = {};
    for (const r of rows || []) if (inSpan.has(r.tag)) { const k = key(r); m[k] = (m[k] || 0) + r.n; }
    return m; };
  const views = sum(d.seiten, (r) => alias(r.seite));
  const ways = sum(d.seiten_wege, (r) => alias(r.seite) + '|' + r.weg);
  const order = Object.keys(PAGES).filter((p) => !MERGED[p]);
  const ranked = order.slice().sort((x, y) => ((views[y] || 0) - (views[x] || 0)) || (order.indexOf(x) - order.indexOf(y)));

  const searched = sum(d.seiten_handlungen, (r) => r.handlung);
  const used = searched.suche_benutzt || 0, none = searched.suche_ohne_treffer || 0;
  const viaSearch = Object.keys(PAGES).reduce((x, p) => x + (ways[p + '|suche'] || 0), 0);
  const sc = card('Suche (Zeitraum)', 'halb');
  bars(sc, [[SEARCH.suche_benutzt, used], [SEARCH.suche_ohne_treffer, none], ['Seiten über die Suche geöffnet', viaSearch]], (v) => int(v));

  const done = sum(d.seiten_handlungen, (r) => r.handlung);
  const ac = card('Handlungen (Zeitraum)', 'halb');
  bars(ac, Object.keys(ACTIONS).map((k) => [ACTIONS[k], done[k] || 0]), (v) => int(v));

  const rc = card('Seiten nach Aufrufen (Zeitraum)');
  const top = Math.max(1, ...ranked.map((p) => views[p] || 0));
  const list = $('div', { class: 'liste cols' });
  const SEITEN_SHOWN = 10;
  const extra = [];
  ranked.forEach((p, i) => {
    const v = views[p] || 0;
    const parts = Object.keys(ROUTES).map((w) => {
      const seg = $('div', { class: 'fill' });
      seg.style.width = (((ways[p + '|' + w] || 0) / top) * 100).toFixed(1) + '%';
      seg.style.background = ROUTE_COLORS[w];
      seg.title = ROUTES[w] + ': ' + (ways[p + '|' + w] || 0);
      return seg;
    });
    const line = $('div', { class: 'bar' + (v ? '' : ' dim') }, [
      $('span', { class: 'nm' }, [$('span', { class: 't', text: pageName(p), title: pageName(p) }), $('span', { class: 'grp', text: PAGES[p][0] })]),
      $('div', { class: 'track stack' }, parts), $('span', { class: 'n', text: String(v) })]);
    if (i >= SEITEN_SHOWN) { extra.push(line); line.hidden = true; }
    list.appendChild(line);
  });
  rc.appendChild(list);
  if (extra.length) {
    let o = false;
    const label = (x) => (x ? 'Nur die ersten ' + SEITEN_SHOWN : 'Alle Seiten zeigen (' + ranked.length + ')');
    const b = foldButton(rc, label, () => { o = !o; for (const x of extra) x.hidden = !o; return o; });
    b.textContent = label(false); b.setAttribute('aria-expanded', 'false');
  }
  rc.appendChild(legend(Object.keys(ROUTES).map((w) => ({ name: ROUTES[w], color: ROUTE_COLORS[w] }))));

  // Klicks bis zum Ziel: je Seite die Verteilung 0 … MAX_CLICKS+ und ihr Median.
  const dist = {};
  for (const r of d.seiten_klicks || []) {
    if (!inSpan.has(r.tag)) continue;
    const k = Math.min(Number(r.klicks), MAX_CLICKS);
    const m = dist[alias(r.seite)] = dist[alias(r.seite)] || {};
    m[k] = (m[k] || 0) + r.n;
  }
  const med = (m) => { const n = Object.values(m).reduce((x, y) => x + y, 0); let run = 0;
    for (let k = 0; k <= MAX_CLICKS; k++) { run += m[k] || 0; if (run * 2 >= n) return k; } return MAX_CLICKS; };
  const kc = card('Klicks bis zum Ziel (Zeitraum)');
  const targets = Object.keys(dist).filter((p) => PAGES[p])
    .map((p) => [p, Object.values(dist[p]).reduce((x, y) => x + y, 0)])
    .sort((x, y) => (y[1] - x[1]) || (order.indexOf(x[0]) - order.indexOf(y[0])));
  if (!targets.length) kc.appendChild($('div', { class: 'empty', text: 'Noch keine Daten.' }));
  else {
    const axis = $('div', { class: 'hist axis' });
    for (let k = 0; k <= MAX_CLICKS; k++) axis.appendChild($('span', { text: stepName(k) }));
    const head = $('tr', {}, [$('th', { text: 'Seite' }), $('th', { text: 'erreicht' }), $('th', { text: 'Median' }),
      $('th', {}, [document.createTextNode('Verteilung (Klicks) '), axis])]);
    const body = targets.map(([p, n]) => {
      const m = dist[p]; const hi = Math.max(1, ...Object.values(m));
      const hist = $('div', { class: 'hist' });
      for (let k = 0; k <= MAX_CLICKS; k++) {
        const x = $('div'); x.style.height = (((m[k] || 0) / hi) * 100).toFixed(0) + '%';
        if (!m[k]) x.style.background = 'var(--linie)';
        x.title = clicksText(k) + ': ' + (m[k] || 0); hist.appendChild(x);
      }
      return $('tr', {}, [$('td', { text: pageName(p) }), $('td', { class: 'num', text: String(n) }),
        $('td', { class: 'num', text: stepName(med(m)) }), $('td', { class: 'num' }, [hist])]);
    });
    kc.appendChild($('div', { class: 'scroll' }, [$('table', { class: 'tab' }, [$('thead', {}, [head]), $('tbody', {}, body)])]));
  }

  const miss = sum(d.seiten_fehlgriffe, (r) => alias(r.von) + '>' + alias(r.nach));
  const pairs = Object.entries(miss).filter(([k]) => k.split('>').every((p) => PAGES[p]))
    .sort((x, y) => y[1] - x[1]).slice(0, 15)
    .map(([k, n]) => { const [x, y] = k.split('>'); return [pageName(x) + ' → ' + pageName(y), n]; });
  const mc = card('Fehlgriffe (Zeitraum)', 'halb');
  bars(mc, pairs, (v) => int(v));
}

// ------------------------------------------------------------ Kopfzeile

function filterText() {
  const parts = [];
  if (filter.system !== 'alle') parts.push(filter.system === 'linux' ? 'Linux' : 'Windows');
  if (filter.version !== 'alle') parts.push('Version ' + filter.version);
  return parts.join(', ');
}

// Die Versionen im geladenen Zeitraum als Auswahl; eine gewählte, die es nicht mehr gibt, bleibt stehen.
function fillVersions(d) {
  const sel = document.getElementById('f-version');
  const list = Array.from(new Set(d.tage.map((r) => r.version))).sort(versionDesc);
  if (filter.version !== 'alle' && !list.includes(filter.version)) list.unshift(filter.version);
  sel.textContent = '';
  sel.appendChild($('option', { value: 'alle', text: 'alle Versionen' }));
  for (const v of list) sel.appendChild($('option', { value: v, text: v }));
  sel.value = filter.version;
}

const rangeButtons = Array.from(document.querySelectorAll('#zeitraum button'));
const button = document.getElementById('neu');
const buttonText = document.getElementById('neu-text');
const eigen = document.getElementById('eigen');
const von = document.getElementById('von'), bis = document.getElementById('bis');
async function load() {
  button.disabled = true; buttonText.textContent = 'Lädt …';
  try {
    today = new Date().toISOString().slice(0, 10);
    const days = currentDays();
    // Vom ersten Tag des Zeitraums bis heute; der Worker liefert den Vorzeitraum mit.
    const back = Math.round((Date.parse(today) - Date.parse(days[0])) / 86400000);
    const r = await fetch('/daten?tage=' + Math.max(1, back), { credentials: 'same-origin', redirect: 'manual' });
    // Nach 24 Stunden läuft die Anmeldung ab, dann leitet Access um, und
    // nur ein Neuladen der ganzen Seite führt durch die Anmeldung.
    if (r.type === 'opaqueredirect' || r.status === 0 || r.status === 403) {
      document.getElementById('stand').textContent = 'Anmeldung abgelaufen. Lade die Seite neu (F5).';
      return;
    }
    if (!r.ok) throw new Error('HTTP ' + r.status);
    render(await r.json());
  } catch (e) {
    document.getElementById('stand').textContent = 'Laden fehlgeschlagen (' + e.message + ')';
  } finally {
    button.disabled = false; buttonText.textContent = 'Aktualisieren';
  }
}
const pressed = (b) => { for (const o of rangeButtons) o.setAttribute('aria-pressed', String(o === b)); };
for (const b of rangeButtons) b.addEventListener('click', () => {
  pressed(b);
  if (b.dataset.tage === 'eigen') {
    eigen.hidden = false;
    if (!bis.value) bis.value = dayBefore(today, 1);
    if (!von.value) von.value = dayBefore(today, 30);
    von.focus();
    return;
  }
  eigen.hidden = true;
  range = { tage: Number(b.dataset.tage), von: '', bis: '' };
  load();
});
// Eigener Zeitraum: höchstens 400 Tage zurück, bis spätestens gestern.
document.getElementById('eigen-los').addEventListener('click', () => {
  const last = dayBefore(today, 1), first = dayBefore(today, 400);
  let a = von.value, z = bis.value;
  if (!a || !z) return;
  if (z > last) z = last;
  if (a < first) a = first;
  if (a > z) { const t = a; a = z; z = t; }
  von.value = a; bis.value = z;
  range = { tage: 0, von: a, bis: z };
  load();
});
for (const [id, key] of [['f-system', 'system'], ['f-version', 'version']]) {
  document.getElementById(id).addEventListener('change', (e) => {
    filter[key] = e.target.value;
    if (lastData) render(lastData);
  });
}
// Der Knopf lädt die GANZE Seite neu, nicht nur die Zahlen, sonst blieb nach
// einer neuen Fassung der Übersicht die alte stehen, bis jemand F5 drückt.
button.addEventListener('click', () => location.reload());
load();
setInterval(load, 10 * 60 * 1000);
})();`;
}
