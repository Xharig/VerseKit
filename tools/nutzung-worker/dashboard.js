// SPDX-License-Identifier: GPL-3.0-only
//
// Die private Übersicht auf statistik-versekit.xharig.com. Eine Seite, keine fremden
// Skripte, keine Schriften von außen: Alles steht hier, gezeichnet wird als
// SVG im Browser. Die Content-Security-Policy des Workers lässt nur Skript
// und Stil mit dem Einmal-Wert (`nonce`) dieser Antwort zu, dazu Schrift und
// Bilder als Daten-Adressen.
//
// Aussehen: das gemeinsame Design aller Webseiten (basis.js, unverändert
// aus der Mutterkopie) plus der Stil dieser einen Seite unten. Das Skript
// steht in client.js.

import { ICON } from './icon.js';
import { BASIS_CSS } from './basis.js';
import { FONT_400, FONT_700 } from './schrift.js';
import { MAX_CLICKS } from './pages.js';
import { clientScript } from './client.js';

// basis.css verweist auf Dateien neben der Seite; hier gibt es nur Daten-Adressen.
const BASIS = BASIS_CSS
  .replace('url(schrift/xharig-sans-400.woff2)', `url(${FONT_400})`)
  .replace('url(schrift/xharig-sans-700.woff2)', `url(${FONT_700})`);

const SEITE_CSS = `
/* ---------- Diese Seite ----------
   Nur, was basis.css nicht kennt. Farben für Windows und Linux: blau und
   orange bleiben auch bei Rot-Grün-Schwäche gut trennbar (Okabe und Ito). */
:root{--win:#56b4e9;--lin:#f08a4b;
  --weg-blau:#4a8de0;--weg-rosa:#e08fd0;--weg-grau:#6b7685;--weg-rot:#c8382c;--weg-eis:#8ee5f0;--weg-suche:#9a7bff}
[hidden]{display:none !important}
.kopf nav{gap:14px}
.marke em{margin-left:-5px;font-style:normal;font-weight:400;color:var(--leise)}
.sprache button{
  font:inherit;font-size:14px;font-weight:700;color:var(--leise);background:none;border:0;
  padding:5px 12px;min-height:34px;cursor:pointer;
}
.sprache button:hover{background:var(--hover);color:var(--neon)}
.sprache button[aria-pressed=true]{background:var(--neon);color:var(--grund)}
.knopf.klein{padding:5px 14px;font-size:15px;border-width:1px;border-color:var(--neon);color:var(--neon);gap:8px}
.knopf.klein.leise{border-color:var(--linie-hell);color:var(--text);font-weight:400;font-size:14px}
.knopf.klein:hover{border-color:var(--neon);color:var(--neon);background:var(--neon-dunkel)}
.knopf:disabled{opacity:.5;cursor:default}
.knopf:disabled:hover{border-color:var(--neon);color:var(--neon);background:none}

.seitenkopf{padding:44px 0 6px}
.seitenkopf h1{font-size:clamp(30px,4.5vw,42px);margin:0 0 10px}
.seitenkopf .einleitung{margin:0 0 6px;font-size:17px}
.stand{margin:0 0 22px;color:var(--leise);font-size:15px}

/* Links die Seitenleiste, rechts die gewählte Seite */
.mitte{max-width:1280px}
.layout{display:flex;align-items:flex-start;gap:28px;padding:8px 0 64px}
.seitenleiste{flex:0 0 230px;display:flex;flex-direction:column;gap:2px;padding:10px;background:var(--feld);
  border:1px solid var(--linie);border-radius:var(--rund)}
.seitenleiste .gruppe{display:flex;flex-direction:column;gap:2px}
.gruppen-name{margin:0;padding:12px 10px 4px;font-size:13px;font-weight:700;color:var(--leise)}
.seitenleiste button{font:inherit;font-size:15px;text-align:left;color:var(--text);background:none;border:0;
  border-radius:6px;min-height:40px;padding:4px 10px;cursor:pointer}
.seitenleiste button:hover{background:var(--hover);color:var(--neon)}
.seitenleiste button[aria-current=page]{background:var(--neon-dunkel);color:var(--neon);font-weight:700}
.inhalt-spalte{flex:1 1 0;min-width:0}
.seiten-titel{margin:0 0 4px;font-size:26px;line-height:1.25;max-width:none}
.seiten-titel:focus{outline:none}
.seiten-titel:focus-visible{outline:2px solid var(--neon)}
.seiten-hinweis{margin:0 0 18px;color:var(--leise);font-size:15px}
.karten{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:16px;align-items:start}
.karte{min-width:0;background:var(--flaeche);border:1px solid var(--linie);border-radius:var(--rund);padding:18px 20px 22px}
.karte.breit,.karten > .nichtverknuepft{grid-column:1 / -1}
.karte-kopf{display:flex;justify-content:space-between;align-items:baseline;gap:12px;margin-bottom:12px}
.karte h3{margin:0;font-size:20px;line-height:1.3}
.karte .hinweis{font-size:14px}
.zaehl{flex:none;font:inherit;font-size:14px;color:var(--leise);background:none;border:0;padding:4px 0;min-height:32px;cursor:pointer}
.zaehl:hover,.zaehl[aria-expanded=true]{color:var(--neon)}
.erklaerung{margin:0 0 14px;color:var(--leise)}
.empty{color:var(--leise);padding:6px 0 10px}
.umschalter{display:flex;flex-wrap:wrap;gap:6px;margin:14px 0 10px}
.umschalter button{font:inherit;font-size:14px;color:var(--text);background:none;border:1px solid var(--linie-hell);
  border-radius:6px;min-height:36px;padding:4px 12px;cursor:pointer}
.umschalter button:hover{border-color:var(--neon);color:var(--neon)}
.umschalter button[aria-pressed=true]{background:var(--neon);border-color:var(--neon);color:var(--grund);font-weight:700}

/* Die Fragen der Startseite: so viele Spalten wie Kacheln (--k setzt das Skript), nie eine allein in einer Reihe */
.startkacheln{grid-column:1 / -1;display:grid;grid-template-columns:repeat(var(--k,3),minmax(0,1fr));gap:16px}
.startkachel{display:flex;flex-direction:column;gap:8px;text-align:left;font:inherit;color:var(--text);cursor:pointer;
  background:var(--flaeche);border:2px solid var(--linie);border-radius:var(--rund);padding:20px}
.startkachel:hover{border-color:var(--neon)}
.startkachel .frage-l{font-weight:700;color:var(--leise);font-size:15px}
.startkachel .antwort{font-size:30px;line-height:1.2;font-weight:700}
.startkachel{position:relative}
.startkachel .hinweis-box{font-size:15px}
.bar.vergleich{margin-top:10px;padding-top:10px;border-top:1px dashed var(--linie-hell)}

/* Datenblatt der Kennzahlen: Eckwinkel um alle, Linien dazwischen */
.datenblatt{padding:0}
.zellen{display:grid;gap:1px;background:var(--linie);border-radius:calc(var(--rund) - 1px);overflow:hidden}
.kpis{display:grid;gap:1px;background:var(--linie)}
.kpis.fuenf{grid-template-columns:repeat(5,minmax(0,1fr))}
.kpis.zwei{grid-template-columns:repeat(2,minmax(0,1fr))}
.inhalt h4{margin:18px 0 8px;font-size:14px;font-weight:600}
.kpis.vier{grid-template-columns:repeat(4,minmax(0,1fr))}
.kpi{background:var(--feld);padding:18px 20px 16px}
.kpi .v{font-size:36px;line-height:1.1;font-weight:700;font-variant-numeric:tabular-nums}
.kpi .l{margin-top:6px;color:var(--leise);font-size:14px;line-height:1.4}
/* Erfolgszahlen: Pfeil als Zeichen UND Farbe (auf = Neon, ab = Rot, gleich = leise) */
:root{--ab:#ff7b6b}
.kpi .trend{margin-top:6px;font-size:15px;line-height:1.4;font-weight:700}
.kpi .trend .pfeil{margin-right:6px}
.trend.auf,.trend.neu{color:var(--neon)}
.trend.ab{color:var(--ab)}
.trend.gleich,.trend.keiner{color:var(--leise);font-weight:400}
.kpi .v.wartet{font-size:22px;line-height:1.3;color:var(--leise);padding-top:6px}
.kpi .l.zusatz{margin-top:4px;font-size:13px}
.kpis.sechs{grid-template-columns:repeat(6,minmax(0,1fr))}
.kpis.neben .kpi{padding-top:14px;padding-bottom:12px}
.kpis.neben .kpi .v{font-size:24px}
/* Diagramme */
.bild{padding:14px 16px 8px}
.tipp{margin:0 0 6px;min-height:1.6em;font-size:15px;font-variant-numeric:tabular-nums}
.diagramm svg{display:block;max-width:100%;height:auto;touch-action:pan-y}
.diagramm text{fill:var(--leise);font-size:12px;font-family:inherit}
.legende{display:flex;flex-wrap:wrap;gap:6px 22px;margin-top:14px;color:var(--leise);font-size:14px}
.sw{display:inline-block;width:20px;height:4px;border-radius:2px;margin-right:8px;vertical-align:middle}

/* Balkenlisten */
.bar{display:grid;grid-template-columns:minmax(96px,38%) minmax(0,1fr) auto;gap:14px;align-items:center;
  padding:8px 0;border-bottom:1px solid var(--linie);font-size:15px}
.bar .track{height:8px;background:var(--linie);border-radius:2px;overflow:hidden}
.bar .track.stack{display:flex;gap:2px}
.bar .fill{height:100%;background:var(--neon)}
.bar .n{min-width:52px;text-align:right;color:var(--leise);font-variant-numeric:tabular-nums}
.bar .grp{margin-left:8px;color:var(--leise);font-size:12px}
/* Seitenliste: Name in einer Zeile (zu lang: „…“, ganz im Tooltip), Bereich
   immer darunter, damit jede Zeile gleich hoch ist */
.bar .nm{min-width:0}
.bar .nm .t{display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.bar .nm .grp{display:block;margin-left:0;line-height:1.3;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
/* Versionen: Name und Zahl oben, der Balken darunter (passt auch halbbreit);
   nur auf mittlerer Breite, wo die Liste die ganze Zeile hat, alles in einer Zeile */
.versionen .bar{grid-template-columns:minmax(0,1fr) auto;gap:6px 12px}
.versionen .bar .track{grid-column:1 / -1;grid-row:2}
.versionen .bar .n{grid-row:1;grid-column:2}
@media (min-width:700px) and (max-width:999px){
  .versionen .bar{grid-template-columns:minmax(96px,200px) minmax(0,1fr) 250px;gap:14px}
  .versionen .bar .track{grid-column:auto;grid-row:auto}
  .versionen .bar .n{grid-row:auto;grid-column:auto}
}
.dim{opacity:.5}
.mehrzeile{margin-top:14px}

/* Tabellen */
.scroll{overflow-x:auto}
.tab{width:100%;border-collapse:collapse;font-size:15px}
.tab th{padding:6px 10px 10px;text-align:left;vertical-align:bottom;color:var(--leise);font-size:14px;
  font-weight:700;border-bottom:1px solid var(--linie-hell)}
.tab td{padding:9px 10px;border-bottom:1px solid var(--linie)}
.tab th:first-child,.tab td:first-child{padding-left:0}
.tab th:not(:first-child){text-align:right}
.tab th.txt{text-align:left}
.tab .num{text-align:right;font-variant-numeric:tabular-nums}
.tab th small{display:block;font-size:12px;font-weight:400;line-height:1.3}
.tab .zahl,.tab .anteil{display:block}
.tab .anteil{font-size:13px;color:var(--leise)}
.hist{display:inline-grid;grid-template-columns:repeat(${MAX_CLICKS + 1},14px);gap:2px;align-items:end;
  height:26px;vertical-align:middle}
.hist div{background:var(--neon);border-radius:1px 1px 0 0;min-height:1px}
.hist.axis{height:auto;align-items:start}
.hist.axis span{color:var(--leise);font-size:11px;font-weight:400;text-align:center}

/* Fragen, Listen, Einzelheiten */
.steuerung{display:flex;flex-direction:column;gap:10px;margin:0 0 8px}
.eigen,.filter{display:flex;flex-wrap:wrap;align-items:center;gap:10px 18px;font-size:15px}
.eigen input,.filter select,.suchfeld input{font:inherit;font-size:15px;color:var(--text);background:var(--feld);border:1px solid var(--linie-hell);
  border-radius:var(--rund);padding:6px 10px;min-height:38px;color-scheme:dark}
.filter label,.eigen label{display:inline-flex;align-items:center;gap:8px;color:var(--leise)}
.suchfeld{display:flex;flex-wrap:wrap;align-items:center;gap:8px 12px;margin:0 0 12px;font-size:15px}
.suchfeld input{flex:1 1 220px;max-width:440px}
.leise{color:var(--leise);font-size:14px}
.zeitraum-text{margin:0;color:var(--leise);font-size:14px}
.kpis.drei{grid-template-columns:repeat(3,minmax(0,1fr))}
.kpi .frage-l{margin:0 0 6px;font-weight:700;color:var(--text);font-size:15px}
/* Erklärungen nur beim Überfahren oder Fokussieren; fest im Fenster, darum kein Sprung im Layout */
.hinweis-box{position:fixed;z-index:30;margin:0;padding:12px 14px;max-width:360px;box-sizing:border-box;
  background:var(--flaeche);color:var(--text);border:1px solid var(--linie-hell);border-radius:var(--rund);
  box-shadow:0 8px 24px rgba(0,0,0,.5);font-size:15px;line-height:1.5;font-weight:400;text-align:left;
  visibility:hidden;opacity:0;pointer-events:none}
.hinweis-box strong{display:block;margin-bottom:4px;color:var(--neon)}
.kpi[tabindex]{cursor:help}
.kpi[tabindex]:focus-visible,.hinweis-ziel:focus-visible{outline:2px solid var(--neon);outline-offset:-2px}
.kpi[tabindex]:hover > .hinweis-box,.kpi[tabindex]:focus > .hinweis-box,
.startkachel:hover > .hinweis-box,.startkachel:focus > .hinweis-box,
.hinweis-ziel:hover + .hinweis-box,.hinweis-ziel:focus + .hinweis-box{visibility:visible;opacity:1}
.was-zeile{margin:0 0 14px;font-size:14px}
.hinweis-ziel{display:inline-block;cursor:help;color:var(--leise);border-bottom:1px dotted var(--leise)}
.hinweis-ziel:hover,.hinweis-ziel:focus{color:var(--text)}
.nichtverknuepft{margin:12px 0 0;padding:8px 12px;border-left:3px solid var(--lin);background:var(--feld);font-size:14px;color:var(--text)}
button.bar.zeile{width:100%;font:inherit;font-size:15px;color:inherit;background:none;border:0;border-bottom:1px solid var(--linie);text-align:left;cursor:pointer}
button.bar.zeile:hover .nm{color:var(--neon)}
.funktionsliste button.bar.zeile .n{min-width:150px;white-space:nowrap}
.bar .trend{font-size:13px;margin-left:6px}
.bar .trend .pfeil{margin-right:4px}
.bar.innen{padding-left:1.4em}
.verlauf{padding:8px 0 12px}
.spalten{display:grid;grid-template-columns:repeat(auto-fill,minmax(170px,1fr));gap:8px 16px;margin:10px 0 0}
.spalten dt{color:var(--leise);font-size:13px}
.spalten dd{margin:0;font-size:18px;font-weight:700;font-variant-numeric:tabular-nums}
.spalten dd.leise{font-weight:400}
.tab td.leise{color:var(--leise)}
.tab td.ganz{white-space:nowrap}
.tab.klein{font-size:14px}
.sortier{font:inherit;color:inherit;background:none;border:0;padding:0;min-height:32px;cursor:pointer}
.sortier:hover{color:var(--neon)}
.stolper{margin:0;padding-left:1.4em;display:grid;gap:12px}
.stolper li{font-size:15px;line-height:1.5}
.stolper li strong{display:block}
.stolper li span{color:var(--leise)}
.diagramm text.marke-name{fill:var(--leise);font-size:11px}
@media (max-width:999px){
  .karten,.startkacheln{grid-template-columns:minmax(0,1fr)}
  .kpis.drei{grid-template-columns:minmax(0,1fr)}
}
/* Schmal: die Leiste steht oben und bricht um */
@media (max-width:860px){
  .layout{flex-direction:column;align-items:stretch;gap:20px}
  .seitenleiste{flex:none;flex-direction:row;flex-wrap:wrap;gap:6px 14px}
  .seitenleiste .gruppe{flex-direction:row;flex-wrap:wrap;align-items:center;gap:4px}
  .gruppen-name{padding:0 4px 0 0}
  .seitenleiste button{min-height:44px;border:1px solid var(--linie)}
}
@media (max-width:640px){
  .kpis.zwei{grid-template-columns:minmax(0,1fr)}
  button.bar.zeile .n,.funktionsliste button.bar.zeile .n{min-width:0}
  .karte{padding:14px 14px 18px}
}

footer{padding:28px 0 36px}
.fussnote{margin:0;color:var(--leise);font-size:14px}

@media (max-width:999px){
  .kpis.vier{grid-template-columns:repeat(2,minmax(0,1fr))}
  /* Fünf: drei oben, zwei darunter, die untere Reihe über die volle Breite */
  .kpis.fuenf{grid-template-columns:repeat(6,minmax(0,1fr))}
  .kpis.fuenf .kpi{grid-column:span 2}
  .kpis.fuenf .kpi:nth-last-child(-n+2){grid-column:span 3}
  .kpis.sechs{grid-template-columns:repeat(3,minmax(0,1fr))}
}
@media (max-width:860px){
  .sprache button{min-height:44px;padding:0 14px}
  .knopf.klein,.schalter{min-height:44px}
  /* Kopf ohne feste Höhe, nicht mehr mitlaufend; die Elemente des Menüs liegen direkt in der Kopfzeile */
  .kopfleiste{position:static}
  .kopf{height:auto;flex-wrap:wrap;padding-top:8px;padding-bottom:12px;gap:10px}
  .kopf nav{display:contents}
  .marke{order:1}
  #zeitraum{order:2}
  #neu{order:3;margin-left:auto}
}
@media (max-width:640px){
  /* Handy: Name und Aktualisieren oben, darunter der Zeitraum */
  #neu{order:2}
  #zeitraum{order:3}
  #zeitraum button{padding:0 8px}
  .seitenkopf{padding-top:28px}
  .kpi{padding:14px 14px 12px}
  .kpi .v{font-size:30px}
  .kpi .v.wartet{font-size:18px}
  .kpi .trend{font-size:14px}
  .kpis.sechs{grid-template-columns:repeat(2,minmax(0,1fr))}
  /* Fünf: zwei und zwei, die letzte über die volle Breite */
  .kpis.fuenf{grid-template-columns:repeat(2,minmax(0,1fr))}
  .kpis.fuenf .kpi,.kpis.fuenf .kpi:nth-last-child(-n+2){grid-column:auto}
  .kpis.fuenf .kpi:last-child{grid-column:1 / -1}
  .kpis.neben .kpi .v{font-size:22px}
  .bild{padding:10px 10px 6px}
  .bar,.versionen .bar{grid-template-columns:minmax(0,1fr) auto;gap:6px 12px}
  .bar .track{grid-column:1 / -1;grid-row:2}
  .bar .n{grid-row:1;grid-column:2}
  .hist{grid-template-columns:repeat(${MAX_CLICKS + 1},9px)}
  .tab{font-size:14px}
  .tab th{font-size:13px}
  .tab th,.tab td{padding-left:5px;padding-right:5px}
}
@media (max-width:420px){
  .neu-text{display:none}
  #neu{min-width:44px;padding:5px 10px;justify-content:center}
}
`;

export function dashboardHtml(nonce) {
  return `<!doctype html>
<html lang="de">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex, nofollow">
<meta name="theme-color" content="#10141c">
<meta name="color-scheme" content="dark">
<title>VerseKit Statistik</title>
<link rel="icon" type="image/png" href="${ICON}">
<style nonce="${nonce}">
${BASIS}
${SEITE_CSS}
</style>
</head>
<body>
<a class="springen" href="#inhalt">Zum Inhalt springen</a>

<header class="kopfleiste">
  <div class="mitte kopf">
    <a class="marke" href="/"><img src="${ICON}" alt="" width="36" height="36"><strong>VerseKit</strong> <em>Statistik</em></a>
    <nav aria-label="Zeitraum und Aktualisieren">
      <div class="sprache" id="zeitraum" role="group" aria-label="Zeitraum">
        <button type="button" data-tage="7" aria-pressed="false">7 Tage</button>
        <button type="button" data-tage="30" aria-pressed="true">30 Tage</button>
        <button type="button" data-tage="90" aria-pressed="false">90 Tage</button>
        <button type="button" data-tage="eigen" aria-pressed="false">eigener</button>
      </div>
      <button class="knopf klein" id="neu" type="button" title="Lädt die Seite neu. Die Zahlen kommen sonst alle 10 Minuten von selbst.">
        <svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/></svg>
        <span class="neu-text" id="neu-text">Aktualisieren</span>
      </button>
    </nav>
  </div>
</header>

<main id="inhalt" class="mitte">
  <div class="seitenkopf">
    <h1>Wie erfolgreich ist VerseKit?</h1>
    <p class="einleitung">Nutzung und Downloads, private Übersicht, nur für dich sichtbar.</p>
    <p class="stand" id="stand" role="status">lädt …</p>
    <div class="steuerung">
      <div class="eigen" id="eigen" hidden>
        <label>von <input type="date" id="von"></label>
        <label>bis <input type="date" id="bis"></label>
        <button class="knopf klein" id="eigen-los" type="button">Zeigen</button>
      </div>
      <div class="filter" role="group" aria-label="Filter">
        <label>Plattform <select id="f-system"><option value="alle">alle</option><option value="windows">Windows</option><option value="linux">Linux</option></select></label>
        <label>Version <select id="f-version"><option value="alle">alle Versionen</option></select></label>
        <span class="leise">Sprache lässt sich nicht filtern, sie wird getrennt gezählt.</span>
      </div>
      <p class="zeitraum-text" id="zeitraum-text"></p>
    </div>
  </div>
  <div class="layout">
    <nav class="seitenleiste" id="leiste" aria-label="Bereiche der Statistik"></nav>
    <div class="inhalt-spalte" id="daten"></div>
  </div>
</main>

<footer>
  <div class="mitte"><p class="fussnote">Gezählt wird ohne Kennung. Es wird keine IP-Adresse gespeichert.</p></div>
</footer>
<script nonce="${nonce}">
${clientScript()}
</script>
</body>
</html>`;
}
