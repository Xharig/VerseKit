// Writes the reference pictures of the design page of the new Stream Deck as SVG text: the drawing code of the page
// runs unchanged in a sandbox, once for every case below. `streamdeck_draft_reference.py` rasterises them in Firefox;
// the Rust test of the plugin draws the same cases and compares the pixels.
//
// Usage: node streamdeck_draft_reference.js <deck-gesamt.html> <out.json>

const fs = require('fs');
const vm = require('vm');

const [, , htmlPath, outPath] = process.argv;
const html = fs.readFileSync(htmlPath, 'utf8');
const from = html.indexOf('globalThis.NAMEN=');
const to = html.indexOf('const P=');
const block = html.slice(from, to);
const context = vm.createContext({ console });
context.globalThis = context;
vm.runInContext(block, context);
vm.runInContext('globalThis.NAMEN={};globalThis.ENGLISCH={};', context);
// The keys the page defines after its data: the page column, the actions, the quantum key and its phases.
const slice = (start, end) => html.slice(html.indexOf(start), html.indexOf(end));
vm.runInContext(
  "const P={Flug:{Flug:1,Kampf:1,Zielhilfe:1,Pips:1},Schiff:{Schiff:1},Kombi:{A:1}};let ber='Flug';const unter={Flug:'Kampf',Schiff:'Schiff',Kombi:'A'};const L={};" +
    slice('const nav=', 'const WT={') +
    // The dial fields: the groups, the frame of a field, the symbols of the game, the fields themselves.
    slice('const GR=', 'const setz='),
  context,
);
// Strips the element the page wraps round every key and field.
const bare = (svg) => svg.replace(/<g-k[^>]*>|<\/g-k>/g, '');

// A fixed trace of readings, the same as in the Rust test.
const TRACE = Array.from({ length: 40 }, (_, i) => 20 + 10 * Math.sin(i / 5) + i);

const CASES = [
  // [name, width, height, expression]
  ['tempo', 144, 144, `t=7;verlauf.length=0;${JSON.stringify(TRACE)}.forEach(y=>verlauf.push(y));linie('Tempo',216)`],
  ['schild-100', 144, 144, `t=7;schild(100)`],
  ['schild-50', 144, 144, `t=7;schild(50)`],
  ['huelle-100', 144, 144, `t=7;balken('Hülle',100)`],
  ['wasserstoff-64', 144, 144, `t=7;balken('Wasserstoff',64)`],
  ['quantum-82', 144, 144, `t=7;balken('Quantum',82)`],
  ['balken-35', 144, 144, `t=7;balken('Quantum',35)`],
  ['balken-12', 144, 144, `t=7;balken('Quantum',12)`],
  ['boost-voll', 144, 144, `t=7;an.Boost=0;vorrat=100;boost()`],
  ['boost-laedt', 144, 144, `t=7;an.Boost=0;vorrat=60;boost()`],
  ['boost-zuendet', 144, 144, `t=7;an.Boost=1;vorrat=60;boost()`],
  ['modus-scm', 144, 144, `t=7;modus('SCM')`],
  ['modus-nav', 144, 144, `t=7;modus('NAV')`],
  ['lampe-0', 144, 144, `t=7;lampe('TREFFER',0)`],
  ['lampe-1', 144, 144, `t=7;lampe('NÄHE',1)`],
  ['lampe-2', 144, 144, `t=7;lampe('SCHILD',2)`],
  ['schalter-an', 144, 144, `t=7;schalter('Fahrwerk',1,'draußen')`],
  ['schalter-aus', 144, 144, `t=7;schalter('Licht',0,'aus')`],
  ['aktion-symbol', 144, 144, `t=7;akt('Karte','map',G).replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
  ['aktion-text', 144, 144, `t=7;akt('Landung',undefined,G).replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
  ['aktion-rot', 144, 144, `t=7;akt('Ablehnen','x',R).replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
  ['wert-waffen', 144, 144, `t=7;wert('Waffen','4 / 4','bereit')`],
  ['ring-41', 144, 144, `t=7;ring('Sauerstoff',41,'41 %')`],
  ['skala-38', 144, 144, `t=7;skala('Körper',38.4,34,40)`],
  ['puls-72', 144, 144, `t=7;puls(72)`],
  ['halt-0', 144, 144, `t=7;hn='';halt('Ausstieg!','x').replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
  ['halt-halb', 144, 144, `t=7;hn='Ausstieg!';ht=t-7.5;halt('Ausstieg!','x').replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
  ['halt-voll', 144, 144, `t=20;hn='Ausstieg!';ht=0;halt('Ausstieg!','x').replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
  ['lampe-thruster', 144, 144, `t=7;lampe('Antrieb'.toUpperCase(),1)`],
  ['seite-hier', 144, 144, `t=7;nav('Flug')`],
  ['seite-andere', 144, 144, `t=7;nav('Schiff')`],
  ['quant-aus', 144, 144, `t=7;SIM.q=0;SIM.qs=0;quant().replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
  ['quant-bereit', 144, 144, `t=7;SIM.q=3;SIM.qs=0;quant().replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
  ['quant-unterwegs', 144, 144, `t=30;SIM.q=5;SIM.qs=0;quant().replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
  ['quant-kuehlt', 144, 144, `t=20;SIM.q=8;SIM.qs=0;quant().replace(/<g-k[^>]*>|<\\/g-k>/g,'')`],
];

// The fields of the dials, 200 × 100, each from a fixed state of the page: calm, nothing under way.
context.bare = bare;
vm.runInContext(
  `globalThis.RESET=()=>{t=7;L.g=0;L.tempo=216;L.s=100;L.h=100;L.f=68;L.r=300;ber='Flug';zoom.v=0;zoom.p=0;zoom.r=0;
    SIM.q=0;SIM.qs=0;SIM.auftrag='';SIM.schiff='';SIM.spiel='';SIM.boden=0;SIM.betreten=0;SIM.seit=0;
    for(const k in reit)delete reit[k];for(const k in stell)delete stell[k];
    verlauf.length=0;fps.length=0;
    for(let i=0;i<40;i++){verlauf.push(10+8*Math.sin(i/6));fps.push(Math.round(68+6*Math.sin(i*.21)))}};`,
  context,
);
const dial = (name, expression) => CASES.push(['dial-' + name, 200, 100, `RESET();bare((${expression}))`]);
for (const [i, n] of ['pilot', 'gesetz', 'sitz'].entries()) dial('pilot-' + n, `INFO.pilot(${i})`);
dial('pilot-leiter', 'zoom.p=1,INFO.pilot(0)');
dial('pilot-gesucht', 'L.g=1,INFO.pilot(0)');
dial('pilot-gesetz-gesucht', 'L.g=1,INFO.pilot(1)');
dial('pilot-fuss', "ber='Zu Fuß',INFO.pilot(2)");
dial('ort-station', 'INFO.ort(0)');
dial('ort-planet', 'zoom.v=1,INFO.ort(0)');
dial('ort-system', 'zoom.v=2,INFO.ort(0)');
dial('ort-betreten', 'SIM.betreten=1,INFO.ort(0)');
dial('ort-gefahr', 'L.g=1,INFO.ort(0)');
for (const [j, name] of ['aus', 'laedt', 'geladen', 'bereit', 'ausrichten', 'unterwegs', 'gleichda', 'angekommen', 'kuehlt'].entries()) {
  dial('reise-' + name, `SIM.q=${j},SIM.qs=t-QP[${j}][1]*(.55+.1*Math.sin(t*.05)),reise()`);
}
dial('reise-zoom1', 'zoom.r=1,SIM.q=5,SIM.qs=t-QP[5][1]*.6,reise()');
dial('reise-zoom2', 'zoom.r=2,SIM.q=5,SIM.qs=t-QP[5][1]*.6,reise()');
dial('auftrag-0', 'INFO.auftrag(0)');
dial('auftrag-ziel', 'SIM.seit=t-t%70,INFO.auftrag(1)');
for (const k of ['neu', 'erledigt', 'fertig', 'knapp', 'kein']) dial('auftrag-' + k, `SIM.auftrag='${k}',INFO.auftrag(0)`);
for (const [i, n] of ['alles', 'kurs', 'tempo', 'hoehe', 'luft', 'g'].entries()) dial('instr-' + n, `INFO.instr(${i})`);
dial('instr-boden', 'SIM.boden=1,INFO.instr(3)');
for (const [i, n] of ['schiff', 'abwehr', 'tank', 'waffen'].entries()) dial('schiff-' + n, `INFO.schiff(${i})`);
dial('schiff-weg', "SIM.schiff='weg',INFO.schiff(0)");
dial('schiff-weg-abwehr', "SIM.schiff='weg',INFO.schiff(1)");
dial('schiff-laedt', "SIM.schiff='laed',INFO.schiff(1)");
dial('schiff-leer', "SIM.schiff='leer',INFO.schiff(2)");
dial('schiff-kein', "SIM.schiff='kein',INFO.schiff(0)");
for (const [i, n] of ['fps', 'last', 'netz', 'spiel'].entries()) dial('fps-' + n, `INFO.fps(${i})`);
for (const k of ['laden', 'menue', 'aus']) dial('fps-' + k, `SIM.spiel='${k}',INFO.fps(0)`);
for (const [i, n] of ['konto', 'exec', 'raffinerie', 'bereit'].entries()) dial('vk-' + n, `INFO.vk(${i})`);
for (const [g, i, n] of [['energie', 0, 'strom'], ['energie', 3, 'schild'], ['ziele', 0, 'feinde'], ['ziele', 1, 'blick'],
  ['ziele', 2, 'unterziel'], ['raketen', 0, 'raketen'], ['turm', 0, 'turm'], ['waffe', 0, 'waffe'], ['laser', 0, 'laser']]) {
  dial('regler-' + n, `regelt('${g}',${i})`);
}

const out = {};
for (const [name, w, h, expression] of CASES) {
  let svg = vm.runInContext(expression, context);
  svg = svg.replace(/<g-k[^>]*>|<\/g-k>/g, '');
  out[name] = { w, h, svg };
}
fs.writeFileSync(outPath, JSON.stringify(out, null, 1), 'utf8');
console.log(Object.keys(out).length + ' cases');
