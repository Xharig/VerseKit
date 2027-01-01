// SPDX-License-Identifier: GPL-3.0-only
//
// Das Skript der Übersicht (läuft im Browser). Es steht als Text hier, weil der
// Worker es in die Seite einsetzt; dashboard.js liefert die Hülle und den Stil.
// ⚠ Im Text darf weder ein Gravis noch ein Dollar mit geschweifter Klammer noch
// ein Rückwärtsschrägstrich stehen (Vorlage-Zeichenkette): Texte also mit "+"
// zusammensetzen.
//
// Aufbau: links die Seitenleiste (SEITEN), rechts nur die gewählte Seite mit
// ihren Karten. Die Startseite beantwortet vier Fragen und führt in die
// Bereiche. EIN Zeitraum für alles mit Vergleich zum gleich langen
// Vorzeitraum, je Kachel ein Satz „Was heißt das?“, Einzelheiten auf Klick.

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
let loadedAt = null;
// Alles, was die Person gewählt hat: Seite, Aufklapper, Umschalter, Sortierung,
// Suchtext. Bleibt beim Neuladen der Zahlen (alle 10 Minuten) erhalten.
const ui = { page: 'start', info: {}, open: {}, more: {}, tab: {}, sort: {}, q: '' };
// Bedienelemente je Kennung, damit der Fokus nach dem Neuzeichnen bleibt.
let keyed = {};

// ------------------------------------------------------------ Die Seiten der Leiste
// Je Seite: Gruppe, Name, ein Satz und die Karten in ihrer Reihenfolge.
const SEITEN = [
  { id: 'start', gruppe: '', label: 'Auf einen Blick', hint: 'Wächst VerseKit, kommen Updates an? Klick auf eine Kachel öffnet ihren Bereich.', karten: ['start', 'startActive', 'startDownloads'] },
  { id: 'wachstum-nutzer', gruppe: 'Wachstum', label: 'Nutzer und Neue', hint: 'Läuft VerseKit, kommen Neue dazu?', karten: ['running'] },
  { id: 'wachstum-aktiv', gruppe: 'Wachstum', label: 'Aktive je Tag und Woche', hint: 'Kurven mit Vorzeitraum und Versionsmarken.', karten: ['active', 'counted'] },
  { id: 'wachstum-bleiben', gruppe: 'Wachstum', label: 'Bleiben sie?', hint: 'Startwochen und wer wiederkommt.', karten: ['staying'] },
  { id: 'wachstum-herkunft', gruppe: 'Wachstum', label: 'Woher kommen Neue?', hint: 'Kanäle und Länder.', karten: ['origin', 'countries'] },
  { id: 'wachstum-github', gruppe: 'Wachstum', label: 'GitHub-Besucher', hint: 'Aufrufe des Repos bei GitHub, woher sie kommen.', karten: ['github'] },
  { id: 'updates-annahme', gruppe: 'Updates', label: 'Update-Annahme', hint: 'Wie schnell Updates ankommen.', karten: ['updates'] },
  { id: 'updates-meldungen', gruppe: 'Updates', label: 'Meldungen je Version', hint: 'Wer läuft gerade mit welcher Version.', karten: ['reports'] },
  { id: 'updates-downloads', gruppe: 'Updates', label: 'Downloads je Version', hint: 'GitHub-Zahlen je Reihe, aufklappbar.', karten: ['downloads'] },
  { id: 'nutzung-funktionen', gruppe: 'Nutzung', label: 'Funktionen', hint: 'Welche Funktionen tragen, Neue gegen Treue.', karten: ['features'] },
  { id: 'nutzung-sprache', gruppe: 'Nutzung', label: 'Sprache und Übersetzung', hint: 'Oberfläche, Spiel, Übersetzung, Linux-Anteil.', karten: ['who', 'languages'] },
  { id: 'nutzung-module', gruppe: 'Nutzung', label: 'Module und Einstellungen', hint: 'Was eingeschaltet ist, welche Kacheln aus sind.', karten: ['modules'] },
  { id: 'nutzung-plugins', gruppe: 'Nutzung', label: 'Stream Deck und Touch Portal', hint: 'Für wie viele Leute die beiden Plugins gepflegt werden, je Fassung.', karten: ['plugins'] },
  { id: 'nutzung-seiten', gruppe: 'Nutzung', label: 'Seiten und Wege', hint: 'Welche Seiten wie oft und über welchen Weg.', karten: ['pages'] },
  { id: 'nutzung-handlungen', gruppe: 'Nutzung', label: 'Handlungen und Ereignisse', hint: 'Was im Spiel und in VerseKit passiert, Fensterdauer.', karten: ['actions'] },
  { id: 'probleme-huerden', gruppe: 'Probleme', label: 'Größte Hürden', hint: 'Die fünf größten, die größte zuerst.', karten: ['stumbling'] },
  { id: 'probleme-klicks', gruppe: 'Probleme', label: 'Klicks bis zum Ziel', hint: 'Für welche Seiten man zu viel klickt.', karten: ['clicks'] },
  { id: 'probleme-fehlgriffe', gruppe: 'Probleme', label: 'Fehlgriffe', hint: 'Falsche Seite erwischt.', karten: ['misses'] },
  { id: 'probleme-suche', gruppe: 'Probleme', label: 'Suche', hint: 'Was die Suche findet und was nicht.', karten: ['search'] },
  { id: 'rohdaten', gruppe: 'Rohdaten', label: 'Alle Rohdaten', hint: 'Alles an einem Ort, mit Suche über alles.', karten: ['raw'] },
];
const pageById = (id) => SEITEN.find((p) => p.id === id);

// ------------------------------------------------------------ Bausteine

// Echter Knopf mit Kennung für den Fokus.
function btn(key, attrs, kids, onClick) {
  const b = $('button', Object.assign({ type: 'button', 'data-key': key }, attrs), kids);
  b.addEventListener('click', onClick);
  keyed[key] = b;
  return b;
}

// Neu zeichnen, ohne Scrollstand und Fokus zu verlieren.
function rerender() {
  if (!lastData) return;
  const active = document.activeElement;
  const key = active && active.getAttribute ? active.getAttribute('data-key') : null;
  const y = window.scrollY;
  render(lastData);
  window.scrollTo(0, y);
  if (key && keyed[key]) keyed[key].focus();
}

// Eine Karte: Überschrift, rechts der Knopf „So wird gezählt“, darunter der Inhalt.
// Gibt den Inhalt zurück. Die Karte hängt schon in der Seite, bevor sie gefüllt
// wird, damit Diagramme ihre Breite kennen.
function card(parent, id, title, info, wide) {
  const sec = $('section', { class: 'karte' + (wide ? ' breit' : ''), id: 'k-' + id, 'aria-labelledby': 'h-' + id });
  const head = $('div', { class: 'karte-kopf' }, [$('h3', { id: 'h-' + id, text: title })]);
  sec.appendChild(head);
  if (info) {
    head.appendChild(btn('info:' + id, { class: 'zaehl', 'aria-expanded': String(!!ui.info[id]) },
      [$('span', { text: 'So wird gezählt' })], () => { ui.info[id] = !ui.info[id]; rerender(); }));
    if (ui.info[id]) sec.appendChild($('p', { class: 'hinweis erklaerung', text: info }));
  }
  const body = $('div', { class: 'inhalt' });
  sec.appendChild(body);
  parent.appendChild(sec);
  return body;
}

const para = (parent, cls, text) => parent.appendChild($('p', { class: cls, text }));
const empty = (parent, text) => parent.appendChild($('div', { class: 'empty', text }));

// Erklärungen stehen nie fest in der Seite, sondern erscheinen beim Überfahren oder
// Fokussieren. Das Feld ist fest im Fenster verankert (fixed): Es verschiebt nichts
// und wird vom Rand der Kachelreihe nicht abgeschnitten.
let hintSeq = 0;
let hintOpen = null;
function hintPlace() {
  if (!hintOpen) return;
  const { owner, box } = hintOpen;
  const r = owner.getBoundingClientRect();
  const vw = window.innerWidth || 800, vh = window.innerHeight || 600;
  const w = Math.min(360, vw - 16);
  box.style.width = w + 'px';
  box.style.left = Math.max(8, Math.min(r.left || 0, vw - w - 8)) + 'px';
  const h = box.offsetHeight || 0, below = (r.bottom || 0) + 6, above = (r.top || 0) - 6 - h;
  box.style.top = (below + h > vh && above > 0 ? above : below) + 'px';
}
function withHint(owner, box) {
  const show = () => { hintOpen = { owner, box }; hintPlace(); };
  const hide = () => { if (hintOpen && hintOpen.owner === owner) hintOpen = null; };
  owner.addEventListener('pointerenter', show);
  owner.addEventListener('focus', show);
  owner.addEventListener('pointerleave', hide);
  owner.addEventListener('blur', hide);
}
window.addEventListener('scroll', hintPlace);

// Das Hinweisfeld mit Überschrift und Satz; id verbindet es mit seinem Auslöser.
function hintBox(id, label, text, tag) {
  return $(tag || 'p', { class: 'hinweis-box', role: 'tooltip', id }, [$('strong', { text: label + ' ' }), document.createTextNode(text)]);
}
// Eine kurze Zeile „label“ in der Karte; der Satz erscheint beim Überfahren.
function hintLine(parent, label, text) {
  const id = 'hinweis-' + (++hintSeq);
  const box = hintBox(id, label, text);
  const owner = $('span', { class: 'hinweis-ziel', tabindex: '0', 'aria-describedby': id, text: label });
  withHint(owner, box);
  parent.appendChild($('p', { class: 'was-zeile' }, [owner, box]));
}
const meaning = (parent, text) => hintLine(parent, 'Was heißt das?', text);

// Sind Plattform oder Version gewählt und greifen in dieser Karte nicht: sichtbar sagen.
function notLinked(parent) {
  if (!filterOn()) return;
  para(parent, 'nichtverknuepft', 'Der Filter Plattform/Version greift hier nicht: Diese Zahlen werden bewusst getrennt von System und Version gezählt. Sie gelten für alle.');
}

// Umschalter in der Karte. options = [[wert, Name]]; gibt den gewählten Wert zurück.
function switcher(parent, id, options) {
  const current = options.some((o) => o[0] === ui.tab[id]) ? ui.tab[id] : options[0][0];
  parent.appendChild($('div', { class: 'umschalter', role: 'group', 'aria-label': 'Ansicht' }, options.map(([value, name]) =>
    btn('tab:' + id + ':' + value, { 'aria-pressed': String(value === current) }, [$('span', { text: name })],
      () => { ui.tab[id] = value; rerender(); }))));
  return current;
}

// Knopf „Alle zeigen (N)“.
function foldButton(parent, id, total, shown) {
  const open = !!ui.more[id];
  const b = btn('more:' + id, { class: 'knopf klein leise', 'aria-expanded': String(open) },
    [$('span', { text: open ? 'Nur die ersten ' + shown : 'Alle zeigen (' + total + ')' })],
    () => { ui.more[id] = !open; rerender(); });
  parent.appendChild($('div', { class: 'mehrzeile' }, [b]));
}

// Eine Kachel: Frage, große Zahl, Pfeil zum Vorzeitraum (Zeichen UND Farbe).
// „Was heißt das?“ erscheint nur beim Überfahren oder Fokussieren der Kachel.
// Wartet sie auf eine Fassung, steht das an der Stelle der Zahl.
function tile(frage, value, tr, was, waits) {
  const line = $('div', { class: 'trend ' + (waits || !tr ? 'keiner' : tr.art) });
  if (!waits && tr && tr.pfeil) line.appendChild($('span', { class: 'pfeil', 'aria-hidden': 'true', text: tr.pfeil }));
  line.appendChild(document.createTextNode(waits ? 'noch keine Daten' : tr ? tr.text : ''));
  const id = 'hinweis-' + (++hintSeq);
  const box = hintBox(id, 'Was heißt das?', was);
  const el = $('div', { class: 'kpi', tabindex: '0', 'aria-describedby': id }, [
    $('div', { class: 'l frage-l', text: frage }),
    $('div', { class: 'v' + (waits ? ' wartet' : ''), text: waits || value }), line, box]);
  withHint(el, box);
  return el;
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
// yfmt(v) = Beschriftung der y-Achse, rest = day shown in the tooltip without a
// pointer (default: the last one).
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
  const rest = opts.rest === undefined ? days.length - 1 : opts.rest;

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
      // At the right edge the name goes left of the line, otherwise it is cut off.
      const edge = Number(i) === days.length - 1;
      const tx = s('text', { x: X(Number(i)) + (edge ? -3 : 3), y: T + 10, class: 'marke-name', 'text-anchor': edge ? 'end' : 'start' }); tx.textContent = names[i][names[i].length - 1].replace(/^v/, '');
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
    svg.addEventListener('pointerleave', () => { guide.setAttribute('visibility', 'hidden'); showDay(rest); });
    holder.appendChild(svg);
    holder.dataset.breite = String(holder.clientWidth);
  }
  showDay(rest);
  charts.push({ holder, draw });
  draw();
}

// Neu zeichnen, was seit dem letzten Mal breiter oder schmaler geworden ist.
const redraw = () => { for (const c of charts) if (c.holder.dataset.breite !== String(c.holder.clientWidth)) c.draw(); };
let resizeTimer = 0;
window.addEventListener('resize', () => { clearTimeout(resizeTimer); resizeTimer = setTimeout(redraw, 150); });

// Balkenlisten: zuerst BARS_SHOWN Zeilen. Eine Zeile ist
// { key, label, title, v, text, extra (Element hinter dem Wert), detail(el),
//   segments (Elemente im Balken), cls, sub }. Mit detail ist sie ein Knopf.
const BARS_SHOWN = 5;
function rowList(parent, id, rows, opts = {}) {
  if (!rows.length) { empty(parent, 'Noch keine Daten.'); return; }
  const shown = opts.shown || BARS_SHOWN;
  const max = opts.max || Math.max(...rows.map((r) => r.v || 0), 1e-9);
  const fold = rows.length > shown;
  const list = $('div', { class: 'liste' + (opts.cls ? ' ' + opts.cls : '') });
  parent.appendChild(list);
  rows.forEach((r, i) => {
    if (fold && !ui.more[id] && i >= shown) return;
    let track;
    if (r.segments) track = $('div', { class: 'track stack' }, r.segments);
    else {
      const fill = $('div', { class: 'fill' }); fill.style.width = (((r.v || 0) / max) * 100).toFixed(1) + '%';
      track = $('div', { class: 'track' }, [fill]);
    }
    const nameBits = [$('span', { class: 't', text: r.label, title: r.title || r.label })];
    if (r.sub) nameBits.push($('span', { class: 'grp', text: r.sub }));
    const nWert = $('span', { class: 'n' }, [document.createTextNode(r.text)]);
    if (r.extra) nWert.appendChild(r.extra);
    const kids = [$('span', { class: 'nm' }, nameBits), track, nWert];
    const cls = 'bar' + (r.cls ? ' ' + r.cls : '');
    if (!r.detail) { list.appendChild($('div', { class: cls }, kids)); return; }
    const key = id + ':' + (r.key || r.label);
    const open = !!ui.open[key];
    const attrs = { class: cls + ' zeile', 'aria-expanded': String(open) };
    if (r.hover) attrs.title = r.hover;
    list.appendChild(btn('row:' + key, attrs, kids, () => { ui.open[key] = !open; rerender(); }));
    if (open) { const el = $('div', { class: 'verlauf' }); list.appendChild(el); r.detail(el); }
  });
  if (fold) foldButton(parent, id, rows.length, shown);
}
function bars(parent, id, rows, fmt) {
  rowList(parent, id, rows.map(([label, v, more]) => ({ label, v, text: fmt(v, more) })));
}

// Sortierbare Tabelle. cols = [{ key, label, num, head (Element), cell(row) -> td }].
// def = [Spalte, 'auf' | 'ab']; ohne def bleibt die Reihenfolge der Zeilen.
function sortTable(parent, id, cols, rows, opts = {}) {
  const sort = ui.sort[id] || opts.def || null;
  const sorted = sort ? sortRows(rows, sort[0], sort[1]) : rows;
  const shown = opts.shown || BARS_SHOWN;
  const fold = !opts.all && sorted.length > shown;
  const list = fold && !ui.more[id] ? sorted.slice(0, shown) : sorted;
  const head = $('tr', {}, cols.map((c) => {
    if (c.head) return $('th', { scope: 'col' }, [c.head]);
    const on = sort && sort[0] === c.key;
    const th = $('th', { scope: 'col', class: c.num ? 'num' : 'txt', 'aria-sort': on ? (sort[1] === 'auf' ? 'ascending' : 'descending') : 'none' });
    th.appendChild(btn('sort:' + id + ':' + c.key, { class: 'sortier', title: 'Nach ' + c.label + ' sortieren' },
      [$('span', { text: c.label + (on ? (sort[1] === 'auf' ? ' ▲' : ' ▼') : '') })], () => {
        ui.sort[id] = [c.key, on ? (sort[1] === 'auf' ? 'ab' : 'auf') : c.num ? 'ab' : 'auf'];
        rerender();
      }));
    return th;
  }));
  parent.appendChild($('div', { class: 'scroll' }, [$('table', { class: 'tab klein' }, [
    $('thead', {}, [head]), $('tbody', {}, list.map((r) => $('tr', {}, cols.map((c) => c.cell(r)))))])]));
  if (fold) foldButton(parent, id, sorted.length, shown);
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
// „vom 20.11. bis 19.12.“ für Sätze, die sonst nur „im Zeitraum“ sagen würden.
const spanFrom = (days) => 'vom ' + short(days[0]) + ' bis ' + short(days[days.length - 1]);
// Der Tag als Text, ab dem der Vergleich geht, oder leer, wenn er sich nicht berechnen lässt.
const compareText = (first, days) => { const t = compareFrom(first, days.length); return t === null ? '' : short(t); };
const keep = (r) => (filter.system === 'alle' || r.system === filter.system) && (filter.version === 'alle' || r.version === filter.version);

// ------------------------------------------------------------ Die Seite

// Alles, was mehrere Karten brauchen, einmal gerechnet.
function prepare(d) {
  const days = currentDays(), prev = prevSpan(days);
  const inSpan = new Set(days);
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
  return { d, days, prev, inSpan, rows, perDay, allDay, sums, marks, marksIn };
}

function render(d) {
  lastData = d;
  const main = document.getElementById('daten'); main.textContent = '';
  charts.length = 0;
  keyed = {};
  const c = prepare(d);
  document.getElementById('zeitraum-text').textContent = 'Zeitraum ' + spanText(c.days) + ', verglichen mit ' + spanText(c.prev);
  fillVersions(d);
  const page = pageById(ui.page);
  main.appendChild($('h2', { class: 'seiten-titel', id: 'seiten-titel', tabindex: '-1', text: page.label }));
  para(main, 'seiten-hinweis', page.hint);
  const box = $('div', { class: 'karten' });
  main.appendChild(box);
  for (const name of page.karten) CARDS[name](box, c);
  document.getElementById('stand').textContent = 'Stand ' + (loadedAt || new Date()).toLocaleString('de-DE')
    + ' · lädt alle 10 Minuten neu';
  redraw();
}

// ------------------------------------------------------------ Auf einen Blick

// Die zwei Fragen oben auf „Auf einen Blick“. Jede Kachel ist ein Knopf in ihren
// Bereich; der Satz dazu erscheint beim Überfahren.
function startCard(parent, c) {
  const box = $('div', { class: 'startkacheln', id: 'k-start' });
  parent.appendChild(box);
  let count = 0;
  const kachel = (key, frage, antwort, satz, ziel) => {
    count++;
    const id = 'hinweis-' + (++hintSeq);
    const hint = hintBox(id, 'Was heißt das?', satz + ' Klick: zum Bereich ' + pageById(ziel).label + '.', 'span');
    const el = btn('start:' + key, { class: 'startkachel', 'aria-describedby': id }, [
      $('span', { class: 'frage-l', text: frage }),
      $('span', { class: 'antwort', text: antwort }), hint], () => go(ziel, true));
    withHint(el, hint);
    box.appendChild(el);
  };
  const { d, days, prev, rows, sums, marks } = c;
  const ages = d.alter || [];

  const a = activeSpan(sums, days, prev), nw = newSpan(ages, days, prev);
  const since = nw.jetzt === null ? newSince(ages, today) : null;
  const newN = since ? since.n : nw.jetzt;
  const ta = trend(a.jetzt, a.vorher, 'prozent', compareText(firstActive(sums), days));
  kachel('wachsen', 'Wächst VerseKit?',
    a.jetzt === null ? NONE : ta.art === 'keiner' ? num1(a.jetzt) : ta.pfeil + ' ' + ta.text.replace(' zum Vorzeitraum', ''),
    a.jetzt === null ? 'Im Zeitraum ' + spanFrom(days) + ' hat sich noch keine Installation gemeldet.'
      : num1(a.jetzt) + ' aktive Rechner je Tag' + (a.vorher === null ? '' : ' (davor ' + num1(a.vorher) + ')')
        + (newN === null ? '.' : ', ' + int(newN) + ' Neue' + (since ? ' seit ' + short(since.seit) : '.')),
    'wachstum-nutzer');

  const typical = typicalDays(c);
  const latest = marks.length ? marks[marks.length - 1] : null;
  // A release of yesterday came out during that day, so most of yesterday's reports came before it: then today counts.
  const fresh = latest !== null && latest.am === dayBefore(today, 1);
  const yesterday = adoption(rows, marks, [fresh ? today : dayBefore(today, 1)])[0];
  kachel('updates', 'Kommen Updates an?', yesterday.anteil === null ? NONE : pct0(yesterday.anteil),
    !latest ? 'Im Zeitraum kam keine fertige Version heraus.'
      : (yesterday.anteil === null ? (fresh ? 'Heute kam noch keine Meldung.' : 'Gestern kam keine Meldung.')
        : (fresh ? 'heute bisher auf ' : 'gestern auf ') + yesterday.version + ' oder neuer' + (typical === null ? '.'
          : '; 80 % ' + (typical === 0 ? 'noch am selben Tag.' : 'nach ' + (typical === 1 ? '1 Tag.' : int(typical) + ' Tagen.'))))
        + (latest.am >= today ? ' ' + latest.tag + ' seit heute.' : ''),
    'updates-annahme');

  const pf = pluginFigures(c);
  const both = (p) => (p.anteil === null ? NONE : pct0(p.anteil));
  kachel('plugins', 'Wer nutzt die Plugins?',
    pf.sd.anteil === null && pf.tp.anteil === null ? NONE : 'SD ' + both(pf.sd) + ' · TP ' + both(pf.tp),
    pf.sd.anteil === null && pf.tp.anteil === null ? 'Noch keine Meldung mit der Angabe (ab VerseKit 5.12).'
      : 'Anteil der Meldungen mit verbundenem Stream-Deck- (SD) und Touch-Portal-Plugin (TP)'
        + (pf.sd.jeTag === null ? '' : ', Stream Deck im Schnitt ' + num1(pf.sd.jeTag) + ' Installationen je Tag') + '.',
    'nutzung-plugins');
  // Spalten = Kacheln: Die Reihe füllt die Breite, keine Kachel steht allein.
  box.style.cssText = '--k:' + count;
}

// ------------------------------------------------------------ Wachstum

// Verschiedene Nutzer: nur ab dem ersten Tag, an dem Meldungen die Pause trugen, und nur
// mit Zahl, wenn das Fenster voll ist und fast alle Meldungen das Feld tragen. Sonst
// steht keine Zahl da: Wer mitten im Fenster auf eine Fassung mit dem Feld wechselt,
// würde fehlen, und die Zahl läge unter den Tagesmeldungen.
// Gibt den Satz zurück; er steht beim Überfahren der Kachel „Nutzen es Leute?“.
function userLine(d) {
  const { w7, w30 } = distinctBoth(d.meldungen_pause || [], today);
  if (w30.ab === null) {
    return 'Verschiedene Nutzer: noch nicht berechenbar. Es gibt sie ab VerseKit 5.8.2; bis dahin zählt die Seite Tage mit VerseKit, nicht Personen.';
  }
  // Der Tagesschnitt hier gilt nur für die Tage mit Pause-Daten, nicht für den Zeitraum oben.
  const avg = int(w7.schnitt) + ' Meldungen (gerechnet über die ' + dayWord(w7.tage) + ' seit ' + short(w7.ab) + ', nicht über den ganzen Zeitraum)';
  if (!w7.bereit) {
    const why = w7.voll ? 'weil noch nicht alle eine Fassung ab 5.8.2 haben' : 'weil das Feld erst seit ' + short(w7.ab) + ' mitgeschickt wird';
    return 'Verschiedene Nutzer: noch nicht berechenbar (frühestens ab ' + short(w7.vollAb) + '), ' + why + '. Pro Tag sind es im Schnitt ' + avg + '.';
  }
  const head = w30.bereit
    ? 'mindestens ' + int(w7.nutzer) + ' in 7 Tagen, mindestens ' + int(w30.nutzer) + ' in 30 Tagen. '
    : 'mindestens ' + int(w7.nutzer) + ' in 7 Tagen. ';
  const rest = w30.bereit ? 'Nur Fassungen ab 5.8.2 liefern das; wer älter meldet, fehlt, die echte Zahl kann höher sein.'
    : 'Für 30 Tage ist es noch nicht berechenbar (frühestens ab ' + short(w30.vollAb) + '). Pro Tag sind es im Schnitt ' + avg + '.';
  return 'Verschiedene Nutzer: ' + head + rest;
}

// Die Kachel „Bleiben sie?“: Hauptzahl = wer in Woche 2 (Tag 7 bis 13 nach dem Start)
// mindestens einmal wieder gemeldet hat, von den Neuen der letzten Starttage, deren
// Woche 2 schon vorbei ist. Bis Woche 2 einer ganzen Startwoche gezählt ist, steht
// dort wie in der Ansicht „Bleiben sie?“, ab wann die Zahl möglich ist.
function comebackTile(d, days, ages, noAges) {
  const cb = comebackSpan(d.rueckkehr || [], ages, d.rueckkehr_ab || null, today, days, 'w2');
  if (noAges) return tile('Bleiben sie?', NONE, null, 'Noch keine Zahl.', 'ab VerseKit 5.2');
  const now = cb.jetzt;
  const first = d.rueckkehr_ab ? comebackFirstWeek(d.rueckkehr_ab) : null;
  const early = first !== null && today < first;
  if (early || now.anteil === null) {
    const date = early ? first : null;
    const why = !early && now.grund === 'ohne'
      ? 'weil bei zu vielen Meldungen die Angabe fehlt, wann die letzte war (Fassungen vor 5.8.2)'
      : 'weil die Zähler dafür erst seit ' + (d.rueckkehr_ab ? short(d.rueckkehr_ab) : 'dem Hochladen der neuen Fassung') + ' mitlaufen';
    return tile('Bleiben sie?', NONE, null,
      'Kam in Woche 2 wieder: noch nicht berechenbar' + (date ? ' (ab ' + short(date) + ')' : '') + ', ' + why + '.',
      date ? 'ab ' + short(date) : 'noch offen');
  }
  const tr = trend(now.anteil, cb.vorher.anteil, 'punkte');
  const of = now.teil ? ' (von diesen ' + dayWord(now.von) + ' zählen erst ' + dayWord(now.tage) + ', der Rest liegt vor dem Beginn der Zähler)' : '';
  return tile('Bleiben sie?', pct0(now.anteil), tr,
    int(now.n) + ' von ' + int(now.neu) + ' Neuen, die vom ' + short(cb.von) + ' bis ' + short(cb.bis)
      + ' starteten, kamen in Woche 2 (Tag 7 bis 13 nach dem Start) mindestens einmal wieder' + of + '.');
}

const INFO_LAEUFT = 'Aktiv = hat sich an dem Tag gemeldet (UTC), jede Installation höchstens einmal am Tag, ohne Kennung. Wer die Meldung abschaltet, fehlt. Der Zeitraum endet gestern, weil heute noch nicht zu Ende ist. Pfeil = Zeitraum gegen den gleich langen Zeitraum davor, in Klammern dessen Wert. Neue und Bleiben erst ab VerseKit 5.2: Neu = Alter 0. Bleiben = von den Neuen der letzten Starttage, deren Woche 2 schon vorbei ist (so viele Starttage wie der Zeitraum lang ist, davor der gleich lange Abschnitt), wie viele in Woche 2 (Tag 7 bis 13 nach dem Start) mindestens einmal wieder gemeldet haben. Eine Zahl für Bleiben gibt es erst, wenn die Zähler laufen (Hochladen der neuen Fassung) und Woche 2 einer ganzen Startwoche gezählt ist. Verschiedene Nutzer ab 5.9: jede Meldung schickt, wie viele Tage seit ihrer letzten vergangen sind; ist das länger als die Tage seit Beginn des Fensters, ist es die erste dieser Installation im Fenster. Reichweite zählt nur Downloads über xharig.com/windows und /linux.';

// 1. Läuft VerseKit?
function running(parent, c) {
  const { d, days, prev, sums } = c;
  const b = card(parent, 'running', 'Läuft VerseKit?', INFO_LAEUFT, true);
  const ages = d.alter || [];
  const a = activeSpan(sums, days, prev), nw = newSpan(ages, days, prev);
  const since = nw.jetzt === null ? newSince(ages, today) : null;
  const kurz = (d.kurzlinks || []).filter((r) => filter.system === 'alle' || r.system === filter.system);
  const reach = { jetzt: sumDays(kurz, days), vorher: sumDays(kurz, prev) };
  const noAges = !ages.length;
  const ta = trend(a.jetzt, a.vorher, 'prozent', compareText(firstActive(sums), days));
  if (a.vorher !== null && ta.art !== 'keiner') ta.text += ' (' + num1(a.vorher) + ')';
  const tb = since ? { art: 'keiner', pfeil: '', text: 'seit ' + short(since.seit) }
    : trend(nw.jetzt, nw.vorher, 'prozent', compareText(firstAge(ages), days));
  if (!since && nw.vorher !== null && tb.art !== 'keiner') tb.text += ' (' + int(nw.vorher) + ')';
  const tr = trend(reach.jetzt, reach.vorher, 'prozent');
  if (tr.art !== 'keiner') tr.text += ' (' + int(reach.vorher) + ')';
  const newN = since ? since.n : nw.jetzt;
  tiles(b, [
    tile('Nutzen es Leute?', a.jetzt === null ? NONE : num1(a.jetzt), ta,
      (a.jetzt === null ? 'Im Zeitraum ' + spanFrom(days) + ' hat sich noch keine Installation gemeldet.'
        : 'Im Schnitt war VerseKit an einem Tag auf ' + num1(a.jetzt) + ' Rechnern an, gerechnet über den ganzen Zeitraum, ' + spanText(days) + '.') + ' ' + userLine(d)),
    tile('Kommen neue dazu?', newN === null ? NONE : int(newN), tb,
      newN === null ? 'Noch keine Zahl.' : int(newN) + (newN === 1 ? ' Installation hat ' : ' Installationen haben ')
        + 'VerseKit ' + (since ? 'seit ' + short(since.seit) : spanFrom(days)) + ' zum ersten Mal gestartet.', noAges ? 'ab VerseKit 5.2' : ''),
    comebackTile(d, days, ages, noAges),
    tile('Reichweite', int(reach.jetzt), tr,
      int(reach.jetzt) + ' Downloads über die Webseite ' + spanFrom(days) + '. Das sind neue Leute, Auto-Updates zählen hier nicht.'),
  ]);
  if (filterOn()) para(b, 'hinweis', 'Gefiltert: ' + filterText() + '. Neue, Bleiben und verschiedene Nutzer gelten für alle, die sind nicht mit System und Version verknüpft.');
}

// Aktive je Tag oder je Woche, darunter heute, gestern, bester Tag, Downloads gesamt.
// Mit start (auf „Auf einen Blick“) eigene Kennung und zuerst „je Woche“.
function active(parent, c, start) {
  const { d, days, prev, perDay, sums, marksIn } = c;
  const cardId = start ? 'start-active' : 'active';
  const b = card(parent, cardId, 'Aktive Installationen', 'Aktiv = hat sich an dem Tag gemeldet (UTC), jede Installation höchstens einmal am Tag, ohne Kennung. Der Zeitraum endet gestern. Gestrichelt der gleich lange Vorzeitraum. Die Wochenkurve zeigt je Woche (Montag bis Sonntag) den Schnitt der vollen Tage. Senkrechte Striche: fertige Versionen. Überfahren oder Antippen zeigt Tag, Wert und Version.', true);
  const modes = [['tag', 'je Tag'], ['woche', 'je Woche']];
  const which = switcher(b, cardId, start ? modes.reverse() : modes);
  if (which === 'tag') {
    // Tageskurve des Zeitraums, darunter gestrichelt der Vorzeitraum.
    const cur = days.map((t) => perDay[t] || 0), before = prev.map((t) => perDay[t] || 0);
    lineChart(b, days, [
      { name: 'aktiv je Tag', color: C_ALL, values: cur, fill: true, width: 2.5 },
      { name: 'Vorzeitraum', color: C_PREV, dash: true, values: before, dates: prev }],
      'Aktive Installationen je Tag, gestrichelt der Vorzeitraum', { marks: marksIn(days) });
  } else {
    const weeks = weeklyActive(sums, today);
    if (!weeks.length) empty(b, 'Noch keine Daten.');
    else {
      const weekOf = (day) => weeks.findIndex((w) => w.ab <= day && day <= dayBefore(w.ab, -6));
      const wm = c.marks.map((r) => ({ i: weekOf(r.am), name: r.tag })).filter((x) => x.i >= 0);
      lineChart(b, weeks.map((w) => w.ab), [
        { name: 'Schnitt je Tag', color: C_ALL, values: weeks.map((w) => w.schnitt), fill: true, width: 2.5, fmt: num1 }],
        'Aktive Nutzer je Woche, mit Markierungen der Versionen',
        { marks: wm, when: (i) => 'Woche ab ' + short(weeks[i].ab) + (weeks[i].tage < 7 ? ' (' + dayWord(weeks[i].tage) + ')' : '') });
    }
  }
  if (filterOn()) para(b, 'hinweis', 'Gefiltert: ' + filterText() + '. Neue, Bleiben und verschiedene Nutzer gelten für alle, die sind nicht mit System und Version verknüpft.');
  const peak = Math.max(0, ...days.map((t) => perDay[t] || 0));
  const peakDay = days.find((t) => (perDay[t] || 0) === peak);
  const dlNow = (d.downloads || []).reduce((x, r) => x + r.windows + r.linux, 0);
  const lastV = (d.verlauf || [])[(d.verlauf || []).length - 1];
  const kpi = (v, l) => $('div', { class: 'kpi' }, [$('div', { class: 'v', text: String(v) }), $('div', { class: 'l', text: l })]);
  // Die laufende Woche: Schnitt der vollen Tage seit Montag (am Montag noch keiner).
  const thisWeek = weeklyActive(sums, today).filter((w) => w.ab === monday(today))[0];
  tiles(b, [
    kpi(int(perDay[today] || 0), 'aktiv heute bisher'),
    kpi(int(perDay[dayBefore(today, 1)] || 0), 'aktiv gestern'),
    kpi(thisWeek ? num1(thisWeek.schnitt) : NONE, 'aktiv diese Woche (Schnitt je Tag' + (thisWeek ? ', ' + dayWord(thisWeek.tage) : '') + ')'),
    kpi(int(peak), 'bester Tag ' + spanFrom(days) + (peak && peakDay ? ' (' + short(peakDay) + ')' : '')),
    kpi(int(lastV ? Math.max(lastV.je_gesehen, dlNow) : dlNow), 'Downloads gesamt (mit gelöschten, mit Updates)')], 'fuenf neben');
}

// 3. Bleiben sie?
function staying(parent, c) {
  const { d, days } = c;
  const b = card(parent, 'staying', 'Bleiben sie?', 'Je Startwoche (Montag bis Sonntag): wie viele Installationen neu waren (Alter 0) und welcher Anteil davon in Woche 1 (Tag 1 bis 6) oder Woche 2 (Tag 7 bis 13 nach dem Start) mindestens einmal wieder gemeldet hat, jede Installation nur einmal gezählt. Das ist die Hauptzahl, weil nicht jeder täglich spielt. Gerechnet wird beim Eingang der Meldung: eine Meldung mit Alter k und Pause p (Tage seit der letzten Meldung) ist die erste im Fenster, wenn k minus p vor dem Fenster liegt. Gespeichert wird nur dieser Zähler je Starttag, keine Kennung. Die Zähler laufen erst ab dem Hochladen der neuen Fassung und brauchen Fassungen ab 5.8.2 (die Pause). Monat 2 (Tag 30 bis 59) zählt nur Meldungen ab VerseKit 5.10.0, denn erst diese Fassung meldet das Alter bis 60 (ältere bis 31); bis fast alle Meldungen von ihr kommen, steht dort „ab 5.10.0“, und wer noch älter meldet, fehlt in der Zahl. Der Balken in der Liste zeigt Woche 2; ein Klick auf die Startwoche zeigt alle Spalten.', true);
  const rows = cohortTable(d.alter || [], days, today);
  if (!rows.length) { empty(b, 'Noch keine Daten (ab VerseKit 5.2).'); notLinked(b); return; }
  // Monat 2 (Alter 30 bis 59) kennt nur Fassungen ab 5.10.0; es zählt erst, wenn fast alle Meldungen von ihnen kommen.
  const modern = modernSince(d.tage || [], today, '5.10.0-rc0', 0.95);
  const back = comebackTable(d.rueckkehr || [], d.alter || [], d.rueckkehr_ab || null, days, today, modern);
  const backOf = {};
  for (const r of back) backOf[r.ab] = r;
  const best = back.find((r) => r.w2 && r.w2.anteil !== null && !r.w2.teil);
  const open = d.rueckkehr_ab ? dayBefore(d.rueckkehr_ab, -7) : null;
  const first = d.rueckkehr_ab ? comebackFirstWeek(d.rueckkehr_ab) : null;
  const early = first !== null && today < first;
  const why = !early && back.some((r) => r.w2 && r.w2.grund === 'ohne')
    ? 'weil bei zu vielen Meldungen die Angabe fehlt, wann die letzte war (Fassungen vor 5.8.2).'
    : 'weil die Zähler dafür erst mit der neuen Fassung der Übersicht mitlaufen und Woche 2 ganz danach liegen muss.';
  const lead = best
    ? 'Von den ' + int(best.w2.neu) + ' Neuen der Woche ab ' + short(best.ab) + ' kamen ' + pct0(best.w2.anteil) + ' in Woche 2 (Tag 7 bis 13 nach dem Start) mindestens einmal wieder.'
    : 'Kam in Woche 2 wieder: noch nicht berechenbar' + (early ? ' (ab ' + short(first) + ')' : '') + ', ' + why;
  meaning(b, lead + ' In der Liste zeigen Balken und Zahl Woche 2. Je länger die Balken, desto besser hält VerseKit die Leute. Klick auf eine Startwoche zeigt alle Spalten.');
  // Eine Zelle: [Text, Erklärung beim Überfahren, blass].
  const cell = (x) => {
    if (!x) return ['offen', 'Dieses Fenster ist noch nicht ganz vorbei oder liegt vor dem Beginn der Zähler.', true];
    if (x.anteil === null) return ['unklar', 'Bei zu vielen Meldungen im Fenster fehlt die Angabe, wann die letzte war (Fassungen vor 5.8.2).', true];
    return [pct0(x.anteil) + (x.teil ? '*' : ''), int(x.n) + ' von ' + int(x.neu) + ' Neuen kamen im Fenster wieder' + (x.teil ? ', nur ' + dayWord(x.tage) + ' von ' + dayWord(x.von) + ' der Woche zählbar' : ''), false];
  };
  rowList(b, 'bleiben', rows.map((r) => {
    const bk = backOf[r.ab] || {};
    return { key: r.ab, label: 'ab ' + short(r.ab) + ' · ' + int(r.neu) + ' Neue', v: bk.w2 ? bk.w2.anteil : 0,
      text: cell(bk.w2 || null)[0], hover: 'Alle Spalten zeigen',
      detail: (el) => {
        const spalten = [['Startwoche', ['ab ' + short(r.ab), '', false]], ['Neue', [int(r.neu), '', false]],
          ['Woche 1 (Tag 1 bis 6)', cell(bk.w1 || null)], ['Woche 2 (Tag 7 bis 13)', cell(bk.w2 || null)],
          ['Monat 2 (Tag 30 bis 59)', modern === null ? ['ab 5.10.0', 'Monat 2 zählt nur Meldungen ab VerseKit 5.10.0, das Alter bis 60 Tage meldet. Es gibt noch nicht genug davon.', true] : cell(bk.m2 || null)]];
        el.appendChild($('dl', { class: 'spalten' }, spalten.map(([name, [text, title, blass]]) => {
          const dd = $('dd', { class: blass ? 'leise' : '', text });
          if (title) dd.setAttribute('title', title);
          return $('div', {}, [$('dt', { text: name }), dd]);
        })));
      } };
  }), { max: 1 });
  // Sichtbar, nicht nur zugeklappt: was offen, unklar und das Sternchen heißen.
  const partial = back.some((r) => [r.w1, r.w2, r.m2].some((x) => x && x.teil));
  para(b, 'hinweis', 'offen = das Fenster ist noch nicht ganz vorbei oder liegt vor dem Beginn der Zähler'
    + (open ? ' (' + short(d.rueckkehr_ab) + ')' : '') + '. unklar = bei zu vielen Meldungen fehlt die Angabe, wann die letzte war.'
    + (partial ? ' * = erst ein Teil der Woche ist so weit: gezählt sind nur die Neuen der Starttage, deren Fenster schon vorbei ist. Bei wenigen Neuen schwankt die Zahl stark; wie viele es sind, steht beim Überfahren.' : ''));
  notLinked(b);
}

// Herkunft: Kanäle des Zeitraums mit Downloads und Besuchen.
function origin(parent, c) {
  const { d, days } = c;
  const b = card(parent, 'origin', 'Woher kommen Neue?', 'Downloads = über xharig.com/windows und /linux, Besuche = Aufrufe von versekit.xharig.com mit demselben Kennzeichen (?ref=). Ohne Kennzeichen = Downloads ohne ?ref=; Besuche ohne Kennzeichen werden nicht gezählt. Roboter zählen nicht. Je Tag zählen höchstens 30 verschiedene Kanäle einzeln, weitere neue Namen stehen unter sonstige.');
  const list = channelList(d.kanaele || [], d.besuche || [], d.kurzlinks || [], days);
  const dlWord = (v) => int(v) + (v === 1 ? ' Download' : ' Downloads');
  bars(b, 'kanaele', list.map((r) => [r.kanal === null ? 'ohne Kennzeichen' : r.kanal, r.downloads, r.besuche]),
    (v, visits) => dlWord(v) + (visits === null ? '' : ' · ' + int(visits) + (visits === 1 ? ' Besuch' : ' Besuche')));
  notLinked(b);
}

// Besucher des Repos bei GitHub. Tage aus github_tage; Quellen und Seiten aus dem
// jüngsten Abruf (Summe der 14 Tage davor, nie über Abrufe addiert).
const githubRows = (c, art) => ((c.d.github || {}).herkunft || []).filter((r) => r.art === art);
const visitText = (r) => int(r.aufrufe) + (r.aufrufe === 1 ? ' Aufruf' : ' Aufrufe') + ' · ' + int(r.personen) + (r.personen === 1 ? ' Person' : ' Personen');
function github(parent, c) {
  const g = c.d.github || { schluessel: false, tage: [], herkunft: [], zuletzt: null, fehler: null };
  const b = card(parent, 'github', 'Besucher bei GitHub', 'Zahlen, die GitHub selbst zum Repo zählt (Traffic), nur github.com, nicht die Webseite und nicht die Downloads. Geholt einmal am Tag; GitHub hält 14 Tage vor, hier bleiben sie. Der jüngste Tag wird beim nächsten Abruf noch berichtigt. Personen zählt GitHub je Tag: Wer an zwei Tagen kommt, zählt zweimal, darum steht hier der Schnitt je Tag und keine Summe. Quellen und Seiten sind die zehn häufigsten der 14 Tage vor dem Abruf.', true);
  if (!g.schluessel) para(b, 'nichtverknuepft', 'Kein GitHub-Schlüssel hinterlegt: Es kommen keine neuen Zahlen dazu.');
  else if (g.fehler !== null) para(b, 'nichtverknuepft', 'Der letzte Abruf bei GitHub ist fehlgeschlagen' + (g.fehler ? ' (Antwort ' + g.fehler + ')' : '') + '. Der nächste stündliche Lauf versucht es wieder.');
  const byDay = {};
  for (const r of g.tage) byDay[r.tag] = r;
  const have = c.days.filter((t) => byDay[t]);
  if (!have.length) { empty(b, 'Für diesen Zeitraum liegen keine Zahlen von GitHub vor.'); }
  else {
    const sum = have.reduce((n, t) => n + byDay[t].aufrufe, 0);
    const mean = have.reduce((n, t) => n + byDay[t].personen, 0) / have.length;
    const before = c.prev.filter((t) => byDay[t]);
    const tr = before.length === c.prev.length && have.length === c.days.length
      ? trend(sum, before.reduce((n, t) => n + byDay[t].aufrufe, 0)) : null;
    tiles(b, [
      tile('Aufrufe', int(sum), tr, 'So oft wurden Seiten des Repos bei GitHub aufgerufen, an ' + dayWord(have.length) + ' des Zeitraums.'),
      tile('Personen je Tag', num1(mean), null, 'So viele verschiedene Besucher zählt GitHub im Schnitt an einem Tag.'),
    ], 'zwei');
    lineChart(b, c.days, [
      { name: 'Aufrufe', color: C_ALL, values: c.days.map((t) => (byDay[t] ? byDay[t].aufrufe : null)), fill: true },
      { name: 'Personen', color: C_WIN, values: c.days.map((t) => (byDay[t] ? byDay[t].personen : null)) },
    ], 'Aufrufe und Personen bei GitHub je Tag', { marks: c.marksIn(c.days) });
  }
  for (const [art, title] of [['quelle', 'Woher sie kommen'], ['seite', 'Meistbesuchte Seiten']]) {
    const rows = githubRows(c, art);
    if (!rows.length) continue;
    b.appendChild($('h4', { text: title + ' · 14 Tage vor dem ' + short(rows[0].tag) }));
    rowList(b, 'github-' + art, rows.map((r) => ({ label: r.name, v: r.aufrufe, text: visitText(r) })));
  }
  notLinked(b);
}

// Länder: Nutzer je Tag (mit Filter) und Downloads über die Kurzlinks.
function countries(parent, c) {
  const { d, days, inSpan, rows } = c;
  const lands = {};
  const row = (k) => (lands[k] = lands[k] || { users: 0, dl: 0 });
  for (const r of rows) if (inSpan.has(r.tag)) row(r.land).users += r.n;
  for (const r of (d.kurzlinks || [])) if (inSpan.has(r.tag) && (filter.system === 'alle' || r.system === filter.system)) row(r.land).dl += r.n;
  const userSum = Object.keys(lands).reduce((x, k) => x + lands[k].users, 0);
  const entries = Object.keys(lands).map((k) => ({ land: landName(k), users: lands[k].users / days.length,
    anteil: userSum ? lands[k].users / userSum : null, dl: lands[k].dl }))
    .sort((x, y) => (y.users - x.users) || (y.dl - x.dl));
  const b = card(parent, 'countries', 'Länder (' + entries.length + ')', 'Land = das Kürzel, das Cloudflare aus der Anfrage ableitet. Nutzer je Tag mit dem Filter Plattform/Version, Downloads nur mit dem Filter Plattform.');
  if (!entries.length) { empty(b, 'Noch keine Daten.'); return; }
  const num = (v) => $('td', { class: 'num', text: v });
  sortTable(b, 'laender', [
    { key: 'land', label: 'Land', cell: (r) => $('td', { text: r.land }) },
    { key: 'users', label: 'Nutzer je Tag', num: true, cell: (r) => num(num1(r.users)) },
    { key: 'anteil', label: 'Anteil', num: true, cell: (r) => num(r.anteil === null ? NONE : pct0(r.anteil)) },
    { key: 'dl', label: 'Downloads', num: true, cell: (r) => num(int(r.dl)) }], entries);
  para(b, 'hinweis', 'Land = das Kürzel, das Cloudflare aus der Anfrage ableitet. Downloads hier nur über die Kurzlinks; direkt bei GitHub und per Auto-Update verrät GitHub kein Land.');
}

// ------------------------------------------------------------ Updates

const typicalDays = (c) => median(daysToShare(c.rows, c.marks, today, 0.8).filter((x) => x.tage !== null).slice(0, 5).map((x) => x.tage));

// 5. Kommen Updates an?
function updates(parent, c) {
  const { d, days, rows, marks, marksIn } = c;
  const b = card(parent, 'updates', 'Kommen Updates an?', 'Update-Annahme = je Tag der Anteil der Aktiven, die auf der neuesten fertigen Version (oder neuer) laufen, die an dem Tag schon draußen war. Wie schnell = je Version die Tage vom Erscheinen bis 80 %, davon der Median der letzten fünf; gerechnet nur mit Versionen, deren Erscheinungstag in den geladenen Tagen liegt (Zeitraum plus Vorzeitraum). Downloads je Tag = Zuwachs aller GitHub-Downloads samt Auto-Updates, stündlich mitgeschrieben.', true);
  const ad = adoption(rows, marks, days);
  const typical = typicalDays(c);
  const newest = newestCard(rows, marks, today);
  tiles(b, [
    tile('Wie schnell?', typical === null ? NONE : int(typical) + (typical === 1 ? ' Tag' : ' Tage'), null,
      typical === null ? 'Noch keine Version hat im geladenen Zeitraum 80 % erreicht. Ein längerer Zeitraum zeigt mehr.'
        : 'So lange dauert es meist, bis 80 % der Aktiven auf einer neuen Fassung sind (Median der letzten Versionen).'),
    tile('Neueste Fassung', newest ? newest.wert : NONE, null,
      newest ? newest.text : 'Im Zeitraum kam keine fertige Version heraus.')], 'zwei');
  const which = switcher(b, 'updates', [['annahme', 'Update-Annahme'], ['downloads', 'Downloads je Tag']]);
  if (which === 'annahme') {
    if (ad.some((x) => x.anteil !== null)) {
      // A release of today has a mark but no point: its share is not known before tomorrow.
      const axis = adoptionDays(days, marks, today);
      const points = axis.length > days.length
        ? ad.concat([{ tag: today, version: marks[marks.length - 1].tag, anteil: null }]) : ad;
      lineChart(b, axis, [{ name: 'auf der neuesten Fassung', color: C_ALL, width: 2.5,
        values: points.map((x) => (x.anteil === null ? null : Math.round(x.anteil * 1000) / 10)),
        fmt: (v) => num1(v) + ' %' }], 'Update-Annahme: Anteil der Aktiven auf der jeweils neuesten fertigen Version',
        { top: 100, yfmt: (v) => v + ' %', marks: marksIn(axis), rest: days.length - 1,
          when: (i) => short(axis[i]) + (points[i].version ? ' (neueste ' + points[i].version + ')' : '') });
    } else empty(b, 'Noch keine Daten.');
  } else {
    // Downloads je Tag aus dem Mitschreiben, mit den Versionen als Markierung.
    const vl = d.verlauf || [];
    const perDl = {};
    for (let i = 1; i < vl.length; i++) perDl[vl[i].tag] = Math.max(0, vl[i].je_gesehen - vl[i - 1].je_gesehen);
    if (vl.length < 2) empty(b, 'Noch zu wenig Messungen. Der Worker schreibt stündlich mit.');
    else lineChart(b, days, [{ name: 'Downloads', color: C_ALL, values: days.map((t) => perDl[t] || 0), fill: true, width: 2.5 }],
      'Downloads je Tag, mit Markierungen der Versionen', { marks: marksIn(days) });
  }
  if (filter.version !== 'alle') para(b, 'nichtverknuepft', 'Der Filter Version greift hier nicht sinnvoll: gezeigt wird, wie viele auf die neueste Fassung wechseln. Plattform wirkt.');
}

// Meldungen je Version. Der Anteil zählt Meldungen über alle Tage des Zeitraums:
// eine Version, die erst vor wenigen Tagen erschien, kann nur diese wenigen Tage tragen.
// Darum steht daneben, seit wann sie draußen ist, und ihr Anteil in den letzten 7 Tagen.
function reports(parent, c) {
  const { d, days } = c;
  const b = card(parent, 'reports', 'Meldungen je Version', 'Anteil an allen Meldungen im Zeitraum; rechts der Anteil der letzten 7 Tage. Beide Zahlen sind sortierbar, vorsortiert nach den letzten 7 Tagen. Der Filter Plattform/Version wirkt hier nicht.');
  const vs = versionShares(d.tage, days, lastDays(today, 7), c.marks);
  const both = days.length > 7;
  const by = both ? switcher(b, 'reports', [['anteil7', 'nach letzte 7 Tage'], ['anteil', 'nach Zeitraum']]) : 'anteil';
  const list = by === 'anteil7' ? sortRows(vs, 'anteil7', 'ab') : vs;
  rowList(b, 'versionen', list.map((v) => ({ label: v.version + (v.seit ? ' · seit ' + short(v.seit) : ''), v: v[by] || 0,
    text: (v.anteil === null ? NONE : pct0(v.anteil)) + (both && v.anteil7 !== null ? ' · letzte 7 Tage ' + pct0(v.anteil7) : '') })), { cls: 'versionen' });
  para(b, 'hinweis', 'Anteil an allen Meldungen ' + spanFrom(days) + '. Eine neue Version hat weniger Tage und kommt darum auf weniger, als heute auf ihr laufen; das zeigt der Anteil der letzten 7 Tage und die Seite „Update-Annahme“.');
  notLinked(b);
}

// Active by fetch: the count of aktiv.json at GitHub, apart from the voluntary report.
function counted(parent, c) {
  const b = card(parent, 'counted', 'Aktive laut Abruf (alle Installationen)', 'Jede veröffentlichte Installation ruft einmal am Tag (UTC) die Datei aktiv.json ihrer Version bei GitHub ab, auch wer „Nutzung zählen“ abgelehnt hat. Hier steht der Unterschied der Zählerstände je Tag und Version, getrennt von der freiwilligen Meldung: beide Zahlen nicht addieren. Ein Tag reicht von etwa 00:17 bis 00:17 UTC. Ab VerseKit 5.15.0. Der Filter Plattform/Version wirkt hier nicht.', true);
  const from = c.days[0];
  const rows = (c.d.aktive || []).filter((r) => r.tag >= from && (r.n > 0 || r.hinweis))
    .map((r) => ({ ...r, note: [r.hinweis, r.laeuft ? 'Tag läuft noch' : ''].filter(Boolean).join(', ') }));
  if (!rows.length) return empty(b, 'Noch keine Daten. Gezählt wird ab VerseKit 5.15.0.');
  sortTable(b, 'counted', [
    { key: 'tag', label: 'Tag', cell: (r) => $('td', { text: short(r.tag) }) },
    { key: 'version', label: 'Version', cell: (r) => $('td', { class: 'ganz', text: r.version }) },
    { key: 'n', label: 'Aktive', num: true, cell: (r) => $('td', { class: 'num', text: int(r.n) }) },
    { key: 'note', label: 'Hinweis', cell: (r) => $('td', { class: 'leise', text: r.note }) },
  ], rows, { def: ['tag', 'ab'], shown: 14 });
}

// Die Downloads je Version, neueste zuerst, gelöschte eingeschlossen.
function releaseRows(d) {
  const current = new Set(d.downloads.map((r) => r.tag));
  const newest = d.downloads.filter((r) => !r.vorab)
    .reduce((x, r) => (!x || String(r.am).localeCompare(String(x.am)) > 0 ? r : x), null);
  const gone = (d.bestand || []).filter((x) => !x.vorab && x.gesamt > 0 && !current.has(x.version))
    .map((x) => ({ tag: x.version, am: x.veroeffentlicht || x.zuletzt, windows: x.windows, linux: x.linux, gesamt: x.gesamt, weg: true }));
  return d.downloads.filter((r) => !r.vorab && (r.windows + r.linux > 0 || r === newest))
    .map((r) => ({ ...r, gesamt: r.windows + r.linux })).concat(gone)
    .sort((x, y) => String(y.am).localeCompare(String(x.am)));
}

// Downloads je Version: Windows und Linux in eigener Farbe; je Reihe (5.5, 5.4 …)
// eine Zeile mit der Summe, auf Klick ihre Versionen. Alles vor 5.0 ist eine Reihe.
// Mit start (auf „Auf einen Blick“): nur die letzten 2 Versionen und zum Vergleich
// die stärkste Version überhaupt, auch wenn sie eine der beiden ist. Dann steht
// darunter die stärkste, die vor ihr erschienen ist.
function downloads(parent, c, start) {
  const d = c.d;
  const b = card(parent, start ? 'start-downloads' : 'downloads', start ? 'Downloads der neuesten Versionen' : 'Downloads je Version (neueste zuerst)', 'Zahlen von GitHub, mit Auto-Updates. Vorabversionen zählen nicht. Gelöschte Versionen stehen mit „gelöscht“. Je Reihe (5.9, 5.8 …) eine Zeile mit der Summe, alles vor 5.0 in einer. Klick auf eine Reihe zeigt ihre Versionen. Der Filter Plattform/Version wirkt hier nicht.', true);
  const rel = releaseRows(d);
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
  if (!rel.length) empty(b, 'Noch keine Daten.');
  const strongest = (rows) => rows.reduce((m, r) => (!m || r.gesamt > m.gesamt ? r : m), null);
  const best = strongest(rel);
  const bestAt = rel.indexOf(best);
  const before = best && bestAt < 2 ? strongest(rel.slice(bestAt + 1)) : null;
  const shownRows = start ? rel.slice(0, 2).concat([best, before].filter(Boolean)) : rel;
  const dlMax = Math.max(1, ...(start ? [] : groups.map((g) => g.gesamt)), ...shownRows.map((r) => r.gesamt));
  const list = $('div', { class: 'liste versionen' });
  b.appendChild(list);
  const parts = (label, r) => {
    const seg = (n, color) => { const f = $('div', { class: 'fill' }); f.style.width = ((n / dlMax) * 100).toFixed(1) + '%'; f.style.background = color; return f; };
    const rest = Math.max(0, r.gesamt - r.windows - r.linux);
    const split = r.windows + r.linux > 0 ? '  (' + r.windows + ' Windows · ' + r.linux + ' Linux)' : '';
    return [$('span', { class: 'nm' }, [$('span', { class: 't', text: label })]),
      $('div', { class: 'track stack' }, [seg(r.windows, C_WIN), seg(r.linux, C_LIN), seg(rest, 'var(--leise)')]),
      $('span', { class: 'n', text: r.gesamt + split })];
  };
  const single = (r, inner) => $('div', { class: 'bar' + (inner ? ' innen' : '') },
    parts(r.tag + ' · ' + short(String(r.am)) + (r.weg ? ' · gelöscht' : ''), r));
  if (start) {
    rel.slice(0, 2).forEach((r) => list.appendChild(single(r, false)));
    const compare = (label, r) => list.appendChild($('div', { class: 'bar vergleich' },
      parts(label + ': ' + r.tag + ' · ' + short(String(r.am)) + (r.weg ? ' · gelöscht' : ''), r)));
    if (best) compare('Vergleich, stärkste bisher', best);
    if (before) compare('Vergleich, stärkste davor', before);
  } else if (rel.length) list.appendChild(single(rel[0], false));
  for (const g of (start ? [] : groups)) {
    const key = 'dl:' + g.key;
    const open = !!ui.open[key];
    const label = (open ? '▾ ' : '▸ ') + g.key + ' · ' + g.rows.length + (g.rows.length === 1 ? ' Version' : ' Versionen');
    list.appendChild(btn('row:' + key, { class: 'bar zeile', 'aria-expanded': String(open) }, parts(label, g),
      () => { ui.open[key] = !open; rerender(); }));
    if (open) for (const r of g.rows) list.appendChild(single(r, true));
  }
  b.appendChild(legend([{ name: 'Windows', color: C_WIN }, { name: 'Linux', color: C_LIN }]));
  if (d.downloads_stand) {
    const at = new Date(d.downloads_stand).toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' });
    para(b, 'hinweis', d.downloads_alt
      ? 'GitHub antwortet gerade nicht. Das sind die Zahlen von ' + at + ' Uhr.' : 'Zahlen von GitHub, Stand ' + at + ' Uhr.');
  } else if (d.downloads_alt) {
    para(b, 'hinweis', 'GitHub antwortet gerade nicht. Es gibt noch keine gespeicherten Zahlen.');
  }
  notLinked(b);
}

// ------------------------------------------------------------ Nutzung

const featureOrder = (now) => Object.keys(FEATURES).sort((x, y) => ((now.je[y] || {}).anteil || 0) - ((now.je[x] || {}).anteil || 0));

// 2. Welche Funktionen tragen?
function features(parent, c) {
  const { d, days, prev } = c;
  const b = card(parent, 'features', 'Welche Funktionen tragen?', 'Anteil = Meldungen, die die Funktion genutzt haben, geteilt durch alle Meldungen im Zeitraum (ein Schnitt über Tage, keine Personenzahl). Genutzt = eine ihrer Seiten auf einem anderen Weg als beim Programmstart geöffnet, oder eine ihrer Handlungen oder Ereignisse (etwa Overlay eingeblendet) kam vor. Ereignisse kennt erst VerseKit 5.9; ältere Fassungen zählen nur über Seiten und Handlungen, Overlay und Stream Deck wirken bei ihnen also seltener. Pfeil = Unterschied zum Vorzeitraum in Prozentpunkten. Neue = Installationen bis 6 Tage, Treue = ab 30 Tagen; die Altersgruppe ist die einzige Verknüpfung.', true);
  const fn = d.funktionen_nutzer || [], grp = d.meldungen_gruppe || [];
  const now = featureShares(fn, grp, days), before = featureShares(fn, grp, prev);
  if (!now.basis) {
    empty(b, 'Noch keine Daten. Die Anteile je Funktion zählt der Worker ab der Fassung, die sie kennt; ältere VerseKit-Fassungen zählen dann sofort mit.');
    notLinked(b);
    return;
  }
  const keys = featureOrder(now);
  const best = keys[0];
  meaning(b, 'In ' + pct0((now.je[best] || { anteil: 0 }).anteil || 0) + ' der Tagesmeldungen kam „' + FEATURES[best]
    + '“ vor: Von den Installationen, die an einem Tag laufen, nutzt im Schnitt so ein Anteil die Funktion. Je länger der Balken, desto mehr brauchen sie. Klick auf eine Zeile zeigt ihren Wochenverlauf und den Vergleich Neue gegen Treue.');
  // Die Zahlen je Funktion gibt es erst ab einem bestimmten Tag: sagen, welche Tage wirklich zählen.
  if (!now.voll) para(b, 'nichtverknuepft', 'Gezählt wird erst seit ' + short(now.ab) + ' (' + now.tage + ' von '
    + days.length + ' Tagen des Zeitraums): Davor gab es diese Zahlen noch nicht. Die Anteile gelten für diese Tage.');
  if (now.voll && !before.voll) para(b, 'hinweis', 'Der Vorzeitraum ist noch nicht ganz gezählt, darum gibt es hier keinen Vergleich.');
  // Neue gegen Treue: Gruppen unter MIN_GROUP Meldungen nicht zeigen.
  const gb = (g) => now.gruppen[g] || 0;
  const rows = keys.map((k) => {
    const x = now.je[k] || { n: 0, anteil: 0 }, y = before.je[k];
    const tr = trend(x.anteil || 0, before.voll && before.basis ? (y ? y.anteil : 0) : null, 'punkte', compareText(now.ab, days));
    const trendEl = $('span', { class: 'trend ' + tr.art }, tr.pfeil ? [$('span', { class: 'pfeil', 'aria-hidden': 'true', text: tr.pfeil }),
      document.createTextNode(tr.text.replace(' zum Vorzeitraum', ''))] : [document.createTextNode(tr.text)]);
    return { key: k, label: FEATURES[k], v: x.anteil || 0, text: pct0(x.anteil || 0) + ' ', extra: trendEl,
      hover: int(x.n) + ' von ' + int(now.basis) + ' Meldungen',
      detail: (el) => {
        const w = featureWeekly(fn, grp, k, today);
        if (w.length < 2) para(el, 'hinweis', 'Noch zu wenige Wochen für einen Verlauf.');
        else lineChart(el, w.map((r) => r.ab), [{ name: FEATURES[k], color: C_ALL, width: 2.5,
          values: w.map((r) => (r.anteil === null ? null : Math.round(r.anteil * 1000) / 10)), fmt: (v) => num1(v) + ' %' }],
          'Wochenverlauf ' + FEATURES[k], { top: 100, yfmt: (v) => v + ' %', when: (i) => 'Woche ab ' + short(w[i].ab) });
        const group = (g, name, sub) => {
          const small = gb(g) < MIN_GROUP;
          const value = $('dd', { class: small ? 'leise' : '', text: small ? NONE : pct0(now.je[k] && now.je[k].gruppen[g] ? now.je[k].gruppen[g] / gb(g) : 0) });
          if (small) value.setAttribute('title', 'weniger als ' + MIN_GROUP + ' Meldungen');
          return $('div', {}, [$('dt', { text: name + ' (' + sub + ', ' + int(gb(g)) + ')' }), value]);
        };
        el.appendChild($('dl', { class: 'spalten' }, [group('neu', 'Neue', 'bis 6 Tage'), group('treu', 'Treue', 'ab 30 Tagen')]));
      } };
  });
  rowList(b, 'funktionen', rows, { max: 1, shown: rows.length, cls: 'funktionsliste' });
  hintLine(b, 'Was nutzen die, die bleiben?',
    'Klick auf eine Funktion: Neue (bis 6 Tage, ' + int(gb('neu')) + ') gegen Treue (ab 30 Tagen, ' + int(gb('treu')) + '). Was Treue deutlich öfter nutzen als Neue, hält die Leute. Was Neue oft probieren und Treue kaum noch, überzeugt nicht auf Dauer. Gruppen unter ' + MIN_GROUP + ' Meldungen bleiben leer.');
  notLinked(b);
}

// Merkmale sind nicht mit System und Version verknüpft: [[Wert, Anzahl]], größter zuerst.
function traitShare(c, trait) {
  const m = {};
  for (const r of c.d.merkmale) if (r.merkmal === trait && c.inSpan.has(r.tag)) m[r.wert] = (m[r.wert] || 0) + r.n;
  return Object.entries(m).sort((x, y) => y[1] - x[1]);
}
// Anteil an allen Meldungen des Zeitraums.
const traitPct = (c) => {
  const base = c.days.reduce((x, t) => x + (c.allDay[t] || 0), 0);
  return (v) => (base ? Math.round((v / base) * 100) + ' %' : NONE);
};
const trPct = (rows) => {
  const base = rows.reduce((x, r) => x + r[1], 0);
  return (v) => (base ? Math.round((v / base) * 100) + ' %' : NONE);
};

// 6. Wer nutzt VerseKit?
function who(parent, c) {
  const { d, inSpan } = c;
  const b = card(parent, 'who', 'Wer nutzt VerseKit?', 'Linux-Anteil = Meldungen von Linux durch alle Meldungen im Zeitraum. Sprache = Anteil an allen Meldungen. Übersetzung = Anteil derer, die eine Übersetzung melden (ab 5.5.0). Merkmale werden getrennt von System und Version gezählt, damit kleine Gruppen nicht erkennbar werden: nicht filterbar.', true);
  const pct = traitPct(c);
  const sys = { Windows: 0, Linux: 0 };
  for (const r of d.tage) if (inSpan.has(r.tag)) sys[r.system === 'linux' ? 'Linux' : 'Windows'] += r.n;
  const sysBase = sys.Windows + sys.Linux;
  const lang = traitShare(c, 'ui'), trRows = traitShare(c, 'tr');
  const tp = trPct(trRows);
  tiles(b, [
    tile('Wie viele auf Linux?', sysBase ? pct0(sys.Linux / sysBase) : NONE, null,
      sysBase ? pct0(sys.Linux / sysBase) + ' der Meldungen kommen von Linux, ' + pct0(sys.Windows / sysBase) + ' von Windows.' : 'Noch keine Meldungen.'),
    tile(lang.length ? 'Wie viele auf ' + langName(lang[0][0]) + '?' : 'Welche Sprache?', lang.length ? pct(lang[0][1]) : NONE, null,
      lang.length ? pct(lang[0][1]) + ' nutzen VerseKit auf ' + langName(lang[0][0]) + '.' : 'Noch keine Daten.'),
    tile('Welche Übersetzung?', trRows.length ? tp(trRows[0][1]) : NONE, null,
      trRows.length ? 'Am häufigsten gewählt: ' + trName(trRows[0][0]) + ' (' + tp(trRows[0][1]) + ' derer, die eine Übersetzung melden).' : 'Noch keine Daten (ab 5.5.0).'),
  ], 'drei');
  para(b, 'hinweis', 'Sprache und Übersetzung lassen sich nicht filtern: Sie werden getrennt von System und Version gezählt, damit kleine Gruppen nicht erkennbar werden.');
}

function languages(parent, c) {
  const b = card(parent, 'languages', 'Sprache und Übersetzung', 'Oberfläche = Merkmal ui, Spiel = game, Übersetzung = tr (ab 5.5.0). Anteile an allen Meldungen im Zeitraum, bei der Übersetzung an denen, die eine melden.', true);
  const which = switcher(b, 'languages', [['ui', 'Sprache der Oberfläche'], ['game', 'Sprache des Spiels'], ['tr', 'Übersetzung (ab 5.5.0)']]);
  const rows = traitShare(c, which);
  if (which === 'tr') bars(b, 'tr', rows.map(([k, v]) => [trName(k), v]), trPct(rows));
  else bars(b, which, rows.map(([k, v]) => [langName(k), v]), traitPct(c));
  notLinked(b);
}

// Plugins: wie viele aktive Installationen am Tag ein verbundenes Stream-Deck- bzw. Touch-Portal-Plugin hatten
// (Merkmale sd_verbunden, tp_verbunden ab VerseKit 5.12) und welche Fassung das Stream-Deck-Plugin hat (sd_version).
// Meldungen ohne das Feld zählen als „unbekannt“, nie als „nein“. Wird getrennt von System und Version gezählt.
function pluginFigures(c) {
  const sum = (trait) => {
    const m = { ja: 0, nein: 0, tage: new Set() };
    for (const r of c.d.merkmale) {
      if (r.merkmal !== trait || !c.inSpan.has(r.tag) || !(r.wert in m)) continue;
      m[r.wert] += r.n;
      m.tage.add(r.tag);
    }
    return m;
  };
  const base = c.days.reduce((x, t) => x + (c.allDay[t] || 0), 0);
  const one = (trait) => {
    const m = sum(trait), known = m.ja + m.nein;
    return { ja: m.ja, nein: m.nein, unbekannt: Math.max(0, base - known), tage: m.tage.size,
             anteil: known ? m.ja / known : null, jeTag: m.tage.size ? m.ja / m.tage.size : null };
  };
  return { sd: one('sd_verbunden'), tp: one('tp_verbunden'), base };
}

// Fassungen ohne die vierte Zahl (den Baustand): gleiche Fassungen zählen zusammen, die häufigste zuerst.
function pluginVersions(rows) {
  const m = {};
  for (const [version, n] of rows) {
    const short = String(version).split('.').slice(0, 3).join('.');
    m[short] = (m[short] || 0) + n;
  }
  return Object.entries(m).sort((x, y) => y[1] - x[1]);
}

function plugins(parent, c) {
  const b = card(parent, 'plugins', 'Stream Deck und Touch Portal', 'Zählt, wie viele Installationen ein verbundenes Plugin hatten: am Tag der Meldung oder im Lauf davor, weil die Meldung schon beim Start hinausgeht. Das Programm meldet nur „Plugin war verbunden: ja oder nein“ und die Fassung des Stream-Deck-Plugins, ohne Kennung und ohne Gerätedaten. Anteil = ja durch (ja + nein) aller Meldungen, die das Feld tragen (ab VerseKit 5.12). Meldungen ohne das Feld zählen als unbekannt, nicht als nein. „Je Tag“ = ja geteilt durch die Tage mit Angabe. Wird getrennt von System und Version gezählt.', true);
  const f = pluginFigures(c);
  const share = (p) => (p.anteil === null ? NONE : pct0(p.anteil));
  const perDay = (p) => (p.jeTag === null ? NONE : num1(p.jeTag));
  tiles(b, [
    tile('Stream Deck verbunden', share(f.sd), null,
      f.sd.anteil === null ? 'Noch keine Meldung mit der Angabe (ab VerseKit 5.12).'
        : share(f.sd) + ' der Meldungen mit Angabe hatten ein verbundenes Stream-Deck-Plugin, im Schnitt ' + perDay(f.sd) + ' Installationen je Tag.'),
    tile('Touch Portal verbunden', share(f.tp), null,
      f.tp.anteil === null ? 'Noch keine Meldung mit der Angabe (ab VerseKit 5.12).'
        : share(f.tp) + ' der Meldungen mit Angabe hatten ein verbundenes Touch-Portal-Plugin, im Schnitt ' + perDay(f.tp) + ' Installationen je Tag.'),
    tile('Ohne Angabe', f.base ? pct0(f.sd.unbekannt / f.base) : NONE, null,
      'Meldungen von Fassungen vor der Angabe zählen als unbekannt, nicht als „nein“. Sie sinken, je mehr Leute aktualisieren.'),
  ], 'drei');
  const versions = pluginVersions(traitShare(c, 'sd_version'));
  const total = versions.reduce((x, r) => x + r[1], 0);
  para(b, 'hinweis', 'Fassungen des Stream-Deck-Plugins (Anzahl der Meldungen und Anteil an den Meldungen mit verbundenem Plugin und bekannter Fassung):');
  if (versions.length) bars(b, 'sd_version', versions, (v) => v.toLocaleString('de-DE') + ' · ' + (total ? Math.round((v / total) * 100) + ' %' : NONE));
  else para(b, 'hinweis', 'Noch keine Daten (ab VerseKit 5.12).');
  notLinked(b);
}

function modules(parent, c) {
  const b = card(parent, 'modules', 'Module und Einstellungen', 'Anteile an allen Meldungen im Zeitraum. Module = eingeschaltete Bereiche. Ausgeblendete Kacheln = was auf der Startseite abgewählt ist. Wird getrennt von System und Version gezählt.', true);
  const which = switcher(b, 'modules', [['module', 'Module an'], ['einstellungen', 'Einstellungen'], ['kacheln', 'Ausgeblendete Kacheln']]);
  const pct = traitPct(c);
  const share = (k) => traitShare(c, k);
  let rows;
  if (which === 'module') {
    const mods = Object.fromEntries(share('mod'));
    rows = [...Object.keys(NAMES.mod).map((k) => [NAMES.mod[k], mods[k] || 0]),
      ...Object.keys(mods).filter((k) => !NAMES.mod[k]).map((k) => [k, mods[k]])];
  } else if (which === 'einstellungen') {
    const yes = (k) => (share(k).find((x) => x[0] === 'ja') || [0, 0])[1];
    rows = [['Testversionen an', yes('rc')], ['Autostart an', yes('autostart')], ['Auto-Update an', yes('update')],
      ...share('overlay').map(([k, v]) => ['Overlay ' + (NAMES.overlay[k] || k), v]),
      ...share('ansicht').map(([k, v]) => ['Ansicht ' + k, v])];
  } else {
    const off = Object.fromEntries(share('kachel_aus'));
    rows = Object.keys(TILES).map((k) => [TILES[k], off[k] || 0]);
  }
  bars(b, which, rows, pct);
  notLinked(b);
}

// ------------------------------------------------------------ Seiten, Handlungen, Probleme

const sumIn = (c, rows, key) => { const m = {};
  for (const r of rows || []) if (c.inSpan.has(r.tag)) { const k = key(r); m[k] = (m[k] || 0) + r.n; }
  return m; };
const pageOrder = () => Object.keys(PAGES).filter((p) => !MERGED[p]);
const viewsOf = (c) => sumIn(c, c.d.seiten, (r) => alias(r.seite));
const waysOf = (c) => sumIn(c, c.d.seiten_wege, (r) => alias(r.seite) + '|' + r.weg);
const rankedPages = (views) => { const order = pageOrder();
  return order.slice().sort((x, y) => ((views[y] || 0) - (views[x] || 0)) || (order.indexOf(x) - order.indexOf(y))); };
const searchRows = (c) => {
  const ways = waysOf(c);
  const done = sumIn(c, c.d.seiten_handlungen, (r) => r.handlung);
  const via = Object.keys(PAGES).reduce((x, p) => x + (ways[p + '|suche'] || 0), 0);
  return [[SEARCH.suche_benutzt, done.suche_benutzt || 0], [SEARCH.suche_ohne_treffer, done.suche_ohne_treffer || 0], ['Seiten über die Suche geöffnet', via]];
};
// Klicks bis zum Ziel: je Seite die Verteilung 0 … MAX_CLICKS+ und ihr Median.
const medianClicks = (m) => { const n = Object.values(m).reduce((x, y) => x + y, 0); let run = 0;
  for (let k = 0; k <= MAX_CLICKS; k++) { run += m[k] || 0; if (run * 2 >= n) return k; } return MAX_CLICKS; };
function clickRows(c) {
  const dist = {};
  for (const r of c.d.seiten_klicks || []) {
    if (!c.inSpan.has(r.tag)) continue;
    const k = Math.min(Number(r.klicks), MAX_CLICKS);
    const m = dist[alias(r.seite)] = dist[alias(r.seite)] || {};
    m[k] = (m[k] || 0) + r.n;
  }
  const order = pageOrder();
  return Object.keys(dist).filter((p) => PAGES[p])
    .map((p) => ({ p, seite: pageName(p), n: Object.values(dist[p]).reduce((x, y) => x + y, 0), median: medianClicks(dist[p]), dist: dist[p] }))
    .sort((x, y) => (y.n - x.n) || (order.indexOf(x.p) - order.indexOf(y.p)));
}
function missPairs(c) {
  const miss = sumIn(c, c.d.seiten_fehlgriffe, (r) => alias(r.von) + '>' + alias(r.nach));
  return Object.entries(miss).filter(([k]) => k.split('>').every((p) => PAGES[p]))
    .sort((x, y) => y[1] - x[1])
    .map(([k, n]) => { const [x, y] = k.split('>'); return [pageName(x) + ' → ' + pageName(y), n]; });
}
const hurdles = (c, max) => stumbles({ fehlgriffe: c.d.seiten_fehlgriffe, handlungen: c.d.seiten_handlungen, klicks: c.d.seiten_klicks, einrichtung: c.d.einrichtung },
  c.days, { seite: pageName, alias, schritt: (k) => SETUP_STEPS[k] || k, schritte: Object.keys(SETUP_STEPS) }, max);

function pages(parent, c) {
  const b = card(parent, 'pages', 'Seiten nach Aufrufen', 'Aufrufe je Seite im Zeitraum, gestapelt nach Weg: Seitenleiste, Sprung im Fenster, Overlay, Tray-Menü, Programmstart, Karte, Pfadzeile, Suche. Überfahren eines Abschnitts zeigt die Zahl. Seiten ohne Aufruf stehen blass dabei. Wird getrennt von System und Version gezählt.', true);
  const views = viewsOf(c), ways = waysOf(c), ranked = rankedPages(views);
  const top = Math.max(1, ...ranked.map((p) => views[p] || 0));
  rowList(b, 'seiten', ranked.map((p) => {
    const v = views[p] || 0;
    const segments = Object.keys(ROUTES).map((w) => {
      const seg = $('div', { class: 'fill' });
      seg.style.width = (((ways[p + '|' + w] || 0) / top) * 100).toFixed(1) + '%';
      seg.style.background = ROUTE_COLORS[w];
      seg.title = ROUTES[w] + ': ' + (ways[p + '|' + w] || 0);
      return seg;
    });
    return { label: pageName(p), sub: PAGES[p][0], text: String(v), segments, cls: v ? '' : 'dim' };
  }), { max: 1 });
  b.appendChild(legend(Object.keys(ROUTES).map((w) => ({ name: ROUTES[w], color: ROUTE_COLORS[w] }))));
  notLinked(b);
}

function actions(parent, c) {
  const b = card(parent, 'actions', 'Handlungen, Ereignisse, Fensterdauer', 'Nur wie oft, nie womit. Handlungen zählt die Seite je Meldung. Ereignisse und Fensterdauer ab 5.8.2.', true);
  const which = switcher(b, 'actions', [['handlungen', 'Handlungen'], ['ereignisse', 'Ereignisse (ab 5.8.2)'], ['fenster', 'Fensterdauer (ab 5.8.2)']]);
  if (which === 'handlungen') {
    const done = sumIn(c, c.d.seiten_handlungen, (r) => r.handlung);
    bars(b, 'handlungen', Object.keys(ACTIONS).map((k) => [ACTIONS[k], done[k] || 0]), (v) => int(v));
  } else if (which === 'ereignisse') {
    const ev = sumIn(c, c.d.ereignisse, (r) => r.ereignis);
    bars(b, 'ereignisse', Object.keys(EVENTS).map((k) => [EVENTS[k], ev[k] || 0]), (v) => int(v));
  } else {
    const fw = sumIn(c, c.d.fenster, (r) => r.stufe);
    para(b, 'hinweis', 'Wie lange das Fenster offen bleibt.');
    bars(b, 'fenster', Object.keys(WINDOW_STEPS).map((k) => [WINDOW_STEPS[k], fw[k] || 0]), (v) => int(v) + ' mal');
  }
  notLinked(b);
}

// 4. Wo stolpern sie?
function stumbling(parent, c) {
  const b = card(parent, 'stumbling', 'Wo stolpern sie?', 'Fehlgriff = Seite nach weniger als 3 Sekunden wieder verlassen, danach auf einer anderen geblieben. Suche ohne Treffer = nur die Anzahl, nie das Suchwort. Schwer zu finden = Seite erst nach 4 oder mehr Klicks erreicht. Einrichtung (ab 5.8.2) = Meldungen von Installationen bis 7 Tage alt, die einen Schritt noch nicht geschafft haben; jede Installation meldet sich in der Zeit bis zu einmal am Tag.', true);
  const list = hurdles(c, 5);
  if (!list.length) empty(b, 'Nichts Auffälliges ' + spanFrom(c.days) + '.');
  else {
    meaning(b, 'Die fünf größten Hürden ' + spanFrom(c.days) + ', die größte zuerst. Hier lohnt sich ein besserer Name, ein kürzerer Weg oder ein Hinweis.');
    b.appendChild($('ol', { class: 'stolper' }, list.map((x) => $('li', {}, [$('strong', { text: x.titel }), $('span', { text: x.detail })]))));
  }
  notLinked(b);
}

function clicks(parent, c) {
  const b = card(parent, 'clicks', 'Klicks bis zum Ziel', 'Je Seite: wie oft sie erreicht wurde, der Median der Klicks dahin und die Verteilung von 0 bis 10 oder mehr Klicks. Überfahren eines Balkens zeigt die Zahl. Sortierbar: nach „Median“ stehen oben die Seiten, für die man am meisten klickt.', true);
  const rows = clickRows(c);
  if (!rows.length) empty(b, 'Noch keine Daten.');
  else {
    const axis = $('div', { class: 'hist axis' });
    for (let k = 0; k <= MAX_CLICKS; k++) axis.appendChild($('span', { text: stepName(k) }));
    const hist = (r) => {
      const hi = Math.max(1, ...Object.values(r.dist));
      const h = $('div', { class: 'hist' });
      for (let k = 0; k <= MAX_CLICKS; k++) {
        const x = $('div'); x.style.height = (((r.dist[k] || 0) / hi) * 100).toFixed(0) + '%';
        if (!r.dist[k]) x.style.background = 'var(--linie)';
        x.title = clicksText(k) + ': ' + (r.dist[k] || 0); h.appendChild(x);
      }
      return h;
    };
    sortTable(b, 'klicks', [
      { key: 'seite', label: 'Seite', cell: (r) => $('td', { text: r.seite }) },
      { key: 'n', label: 'erreicht', num: true, cell: (r) => $('td', { class: 'num', text: String(r.n) }) },
      { key: 'median', label: 'Median', num: true, cell: (r) => $('td', { class: 'num', text: stepName(r.median) }) },
      { key: 'dist', head: $('div', {}, [document.createTextNode('Verteilung (Klicks) '), axis]), cell: (r) => $('td', { class: 'num' }, [hist(r)]) }],
      rows);
  }
  notLinked(b);
}

function misses(parent, c) {
  const b = card(parent, 'misses', 'Fehlgriffe', 'Fehlgriff = Seite nach weniger als 3 Sekunden wieder verlassen, danach auf einer anderen geblieben. Die 15 häufigsten Paare; alle stehen in den Rohdaten.', true);
  bars(b, 'fehlgriffe', missPairs(c).slice(0, 15), (v) => int(v));
  notLinked(b);
}

function search(parent, c) {
  const b = card(parent, 'search', 'Suche', 'Nur die Anzahl, nie das Suchwort.', true);
  bars(b, 'suche', searchRows(c), (v) => int(v));
  notLinked(b);
}

// ------------------------------------------------------------ Rohdaten

// Alle Rohlisten in einer Tabelle: { liste, name, wert (Zahl), text (Anzeige) }.
function rawRows(c) {
  const out = [];
  const add = (liste, name, wert, text) => out.push({ liste, name, wert, text: text === undefined ? int(wert) : text });
  const views = viewsOf(c), ways = waysOf(c);
  for (const p of rankedPages(views)) add('Seite', pageName(p), views[p] || 0, int(views[p] || 0) + ' Aufrufe');
  for (const p of pageOrder()) for (const w of Object.keys(ROUTES)) if (ways[p + '|' + w]) add('Weg', pageName(p) + ' · ' + ROUTES[w], ways[p + '|' + w]);
  for (const r of clickRows(c)) add('Klicks', r.seite + ' (' + int(r.n) + ' mal erreicht)', r.median, 'Median ' + stepName(r.median));
  for (const [name, n] of missPairs(c)) add('Fehlgriff', name, n);
  for (const [name, n] of searchRows(c)) add('Suche', name, n);
  const done = sumIn(c, c.d.seiten_handlungen, (r) => r.handlung);
  for (const k of Object.keys(ACTIONS)) add('Handlung', ACTIONS[k], done[k] || 0);
  const ev = sumIn(c, c.d.ereignisse, (r) => r.ereignis);
  for (const k of Object.keys(EVENTS)) add('Ereignis', EVENTS[k], ev[k] || 0);
  const fw = sumIn(c, c.d.fenster, (r) => r.stufe);
  for (const k of Object.keys(WINDOW_STEPS)) add('Fensterdauer', WINDOW_STEPS[k], fw[k] || 0, int(fw[k] || 0) + ' mal');
  for (const r of releaseRows(c.d)) add('Download', r.tag + ' · ' + short(String(r.am)) + (r.weg ? ' · gelöscht' : ''), r.gesamt,
    int(r.gesamt) + ' (' + r.windows + ' W · ' + r.linux + ' L)');
  for (const [art, liste] of [['quelle', 'GitHub-Quelle'], ['seite', 'GitHub-Seite']]) {
    for (const r of githubRows(c, art)) add(liste, r.name, r.aufrufe, visitText(r));
  }
  for (const v of versionShares(c.d.tage, c.days, lastDays(today, 7), c.marks)) add('Meldungen', v.version, v.n,
    int(v.n) + ' (' + (v.anteil === null ? NONE : pct0(v.anteil)) + ')');
  return out;
}

function raw(parent, c) {
  const b = card(parent, 'raw', 'Alle Rohdaten', 'Seiten, Wege, Klicks, Fehlgriffe, Suche, Handlungen, Ereignisse, Fensterdauer, Downloads und Meldungen je Version, alles im gewählten Zeitraum (Downloads: alle; GitHub-Quellen und -Seiten: letzter Abruf). Suchen filtert sofort, ein Klick auf den Spaltenkopf sortiert. Nicht mit System und Version verknüpft.', true);
  const all = rawRows(c);
  const input = $('input', { type: 'search', id: 'roh-q', 'data-key': 'roh:q', placeholder: 'z. B. Bauplan, Lager, 5.9', autocomplete: 'off' });
  input.value = ui.q;
  keyed['roh:q'] = input;
  b.appendChild($('label', { class: 'suchfeld' }, [$('span', { text: 'Suchen in allen Rohdaten' }), input]));
  const box = $('div', {});
  b.appendChild(box);
  const draw = () => {
    box.textContent = '';
    const q = ui.q.trim().toLowerCase();
    const rows = q ? all.filter((r) => (r.liste + ' ' + r.name + ' ' + r.text).toLowerCase().includes(q)) : all;
    if (!rows.length) { empty(box, q ? 'Nichts gefunden.' : 'Noch keine Daten.'); return; }
    sortTable(box, 'roh', [
      { key: 'liste', label: 'Liste', cell: (r) => $('td', { class: 'leise', text: r.liste }) },
      { key: 'name', label: 'Eintrag', cell: (r) => $('td', { text: r.name }) },
      { key: 'wert', label: 'Wert', num: true, cell: (r) => $('td', { class: 'num', text: r.text }) }],
      rows, { shown: 15, all: !!q });
  };
  input.addEventListener('input', () => { ui.q = input.value; draw(); });
  draw();
  notLinked(b);
}

const CARDS = { counted, start: startCard, startActive: (p, c) => active(p, c, true), startDownloads: (p, c) => downloads(p, c, true), running, active, staying, origin, countries, github, updates, reports, downloads,
  features, who, languages, modules, plugins, pages, actions, stumbling, clicks, misses, search, raw };

// ------------------------------------------------------------ Seitenleiste

const navButtons = {};
function buildNav() {
  const nav = document.getElementById('leiste');
  let group = null, box = null;
  for (const p of SEITEN) {
    if (p.gruppe !== group || !box) {
      group = p.gruppe;
      box = $('div', { class: 'gruppe' });
      if (group) box.appendChild($('p', { class: 'gruppen-name', text: group }));
      nav.appendChild(box);
    }
    const b = $('button', { type: 'button', 'data-page': p.id, text: p.label });
    // Schmal steht die Leiste über dem Inhalt: nach der Wahl dorthin rollen.
    b.addEventListener('click', () => {
      go(p.id);
      if (window.matchMedia && window.matchMedia('(max-width:860px)').matches) document.getElementById('seiten-titel')?.scrollIntoView();
    });
    navButtons[p.id] = b;
    box.appendChild(b);
  }
}
const mark = () => { for (const id of Object.keys(navButtons)) {
  if (id === ui.page) navButtons[id].setAttribute('aria-current', 'page');
  else navButtons[id].removeAttribute('aria-current');
} };
// Eine Seite zeigen. Steht in der Adresse (Zurück-Taste) und wird gemerkt.
function show(id) {
  ui.page = id;
  try { localStorage.setItem('seite', id); } catch (e) { /* nur bequem */ }
  mark();
  if (lastData) render(lastData);
}
function go(id, focus) {
  show(id);
  if (location.hash !== '#' + id) location.hash = id;
  if (focus) { const t = document.getElementById('seiten-titel'); if (t) t.focus(); }
}
// Unbekannte Anker (etwa „Zum Inhalt springen“) lassen die Seite stehen.
window.addEventListener('hashchange', () => {
  const id = location.hash.slice(1);
  if (pageById(id) && id !== ui.page) show(id);
});
function startPage() {
  let id = location.hash.slice(1);
  if (!pageById(id)) { try { id = localStorage.getItem('seite'); } catch (e) { id = null; } }
  ui.page = pageById(id) ? id : 'start';
  history.replaceState(null, '', '#' + ui.page);
  buildNav();
  mark();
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
    const data = await r.json();
    loadedAt = new Date();
    lastData = data;
    rerender();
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
startPage();
load();
setInterval(load, 10 * 60 * 1000);
})();`;
}
