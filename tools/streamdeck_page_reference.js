// Writes the reference pictures of EVERY key of EVERY page of the design page of the new Stream Deck as SVG text:
// the page column (the four area keys), the seven keys of each of the four rows and the fixed column at the right.
// The drawing code of the page runs unchanged in a sandbox, once for every key, from the calm state of the page.
// `streamdeck_draft_reference.py ... seiten` rasterises them in Firefox; the Rust test of the plugin draws the keys
// of the profile with the same values and compares the pixels.
//
// Usage: node streamdeck_page_reference.js <deck-gesamt.html> <out.json>

const fs = require('fs');
const vm = require('vm');

const [, , htmlPath, outPath] = process.argv;
const html = fs.readFileSync(htmlPath, 'utf8');
const from = html.indexOf('globalThis.NAMEN=');
const to = html.indexOf('const P=');
const context = vm.createContext({ console, document: { querySelectorAll: () => [] } });
context.globalThis = context;
vm.runInContext(html.slice(from, to), context);
vm.runInContext('globalThis.NAMEN={};globalThis.ENGLISCH={};', context);
vm.runInContext(html.slice(html.indexOf('const P='), html.indexOf('const setz=')), context);

// A fixed trace of readings, the same as in the Rust test: a slow wave of the speed, drawn between its smallest and
// its largest reading on the lower third of the key (4 to 30 pixels above the foot).
const SPEEDS = Array.from({ length: 40 }, (_, i) => 216 + 14 * Math.sin(i / 6));
const LOW = Math.min(...SPEEDS), HIGH = Math.max(...SPEEDS);
const TRACE = SPEEDS.map((v) => 4 + 26 * ((v - LOW) / (HIGH - LOW)));
context.TRACE = TRACE;

vm.runInContext(
  `globalThis.CALM=()=>{t=7;L.g=0;L.tempo=216;L.s=100;L.h=100;L.f=68;L.r=300;
    SIM.q=0;SIM.qs=0;SIM.auftrag='';SIM.schiff='';SIM.spiel='';SIM.boden=0;SIM.betreten=0;SIM.seit=0;
    an.Boost=0;vorrat=100;hn='';verlauf.length=0;TRACE.forEach(y=>verlauf.push(y))};
   globalThis.PAGES=()=>{const out=[];for(const b of Object.keys(P))for(const u of Object.keys(P[b]))out.push([b,u]);return out};
   globalThis.KEYS=(b,u,i)=>{CALM();ber=b;for(const x of Object.keys(P))unter[x]=Object.keys(P[x])[0];unter[b]=u;
     const q=P[b][u],names=Object.keys(P),r=[];
     const on=x=>x&&x[1]==='s'?(an[x[0]]?1:0):undefined;
     q.z.forEach((row,j)=>{r.push(['n'+j,nav(names[j])]);row.forEach((x,c)=>r.push(['k-r'+j+'c'+c,zeichne(x),on(x)]));r.push(['f'+j,zeichne(FEST[j])])});
     for(const g of Object.keys(reit))delete reit[g];
     q.r.forEach((g,i)=>r.push(['d'+i,reglerbild(g)]));
     return r};`,
  context,
);
const bare = (svg) => svg.replace(/<g-k[^>]*>|<\/g-k>/g, '');
const out = {};
const pages = vm.runInContext('PAGES()', context);
for (const [i, [b, u]] of pages.entries()) {
  const keys = vm.runInContext(`KEYS(${JSON.stringify(b)},${JSON.stringify(u)})`, context);
  for (const [slot, svg, on] of keys) {
    const dial = slot.startsWith('d');
    out[`s${String(i).padStart(2, '0')}-${slot}`] = { w: dial ? 200 : 144, h: dial ? 100 : 144, svg: bare(svg), page: `${b}/${u}`, on };
  }
}
fs.writeFileSync(outPath, JSON.stringify(out, null, 1), 'utf8');
console.log(Object.keys(out).length + ' keys of ' + pages.length + ' pages');
