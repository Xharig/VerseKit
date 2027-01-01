// SPDX-License-Identifier: GPL-3.0-only
// The clickable Stream Deck of the website: draws keys and dials from window.DECK (daten.js) with made-up values.
(()=>{
const {P,FEST,GR,I,CIG,NAMEN:NN,ENGLISCH:EN}=window.DECK;
const W='#ffffff',M='#9aa7b5',R='#ff4d4d',B='#4db2ff',D='#2a323d';let O='#ffb02e';
let t=0,lage='ruhig';const an={Fahrwerk:1,Licht:0,Lampe:0,VTOL:0,Entkoppelt:0,Tempolimit:1,Overlay:1,Modus:0,Boost:0},blitz={};let vorrat=100;
let spr=document.documentElement.lang==='en'?'en':'de';
const de=x=>typeof x==='string'&&Object.hasOwn(NN,x)?NN[x]:x;
const en=x=>{if(typeof x!=='string')return x;if(Object.hasOwn(EN,x))return EN[x];x=x.replace(/noch (\d+) Mio\. km/,'$1 M km left').replace('höchste','peak').replace('heute','today').replace(/^(\d) von (\d)$/,'$1 of $2');return x.replace(/\d[\d.,]*\d/g,z=>z==='5.13'?z:z.replace(/[.,]/g,c=>c==='.'?',':'.'))};
const nm=x=>spr==='en'?en(de(x)):de(x);
let G='#9ce430';
const mische=(f,n)=>'#'+[1,3,5].map((i,j)=>Math.round(parseInt(f.slice(i,i+2),16)*n+[16,21,28][j]*(1-n)).toString(16).padStart(2,'0')).join('');
const T=(x,y,s,f,txt,a='middle',b='')=>`<text x="${x}" y="${y}" font-size="${s}" fill="${f}" text-anchor="${a}" font-family="Xharig Sans" ${b}>${nm(txt)}</text>`;
const fit=(txt,max,s)=>Math.min(s,max/(String(nm(txt)).length*.56));
const ecken=f=>`<path d="M8 30V20A12 12 0 0 1 20 8H30M136 114V124A12 12 0 0 1 124 136H114" fill="none" stroke="${f}" stroke-width="4" stroke-linecap="round"/>`;
const K=(inh,f=G,bg='#10151c')=>`<svg viewBox="0 0 144 144"><rect width="144" height="144" rx="20" fill="${bg}"/>${ecken(f)}${inh}</svg>`;
const kopf=n=>T(72,34,fit(n,108,21),M,n);
const stufe=v=>v<20?R:v<45?O:G;
const blink=()=>.55+.45*Math.sin(t*.9);
const balken=(n,v)=>{const f=stufe(v);return K(kopf(n)+T(72,88,48,f===G?W:f,Math.round(v)+'<tspan font-size="24"> %</tspan>')+`<rect x="20" y="104" width="104" height="14" rx="7" fill="${D}"/><rect x="20" y="104" width="${Math.max(10,104*v/100)}" height="14" rx="7" fill="${f}" opacity="${f===R?blink():1}"/>`,f)};
const wert=(n,v,e='',f=W)=>K(kopf(n)+T(72,94,fit(v,116,50),f,v)+T(72,120,19,M,e));
const bogen=(cx,cy,r,a,b)=>{const p=w=>[cx+r*Math.cos(w),cy+r*Math.sin(w)].map(z=>z.toFixed(1)).join(' ');return `M${p(a)}A${r} ${r} 0 ${b-a>Math.PI?1:0} 1 ${p(b)}`};
const ring=(n,v,txt,f)=>{f=f||stufe(v);const a=-Math.PI/2;return K(kopf(n)+`<circle cx="72" cy="88" r="38" fill="none" stroke="${D}" stroke-width="10"/><path d="${bogen(72,88,38,a,a+Math.PI*1.999*v/100)}" fill="none" stroke="${f}" stroke-width="10" stroke-linecap="round"/>`+T(72,97,fit(txt,58,28),W,txt),f)};
const ekg=x=>{x=((x%36)+36)%36;return x<12?0:x<14?-5:x<16?3:x<18?-30:x<20?16:x<22?0:x<27?-7:0};
const puls=v=>{let p='';const s=v/60;for(let x=14;x<=130;x+=2)p+=(p?'L':'M')+x+' '+(112+ekg(x*.9+t*s*3.2)*.72);const f=v>120?R:v>95?O:G;return K(kopf('Puls')+T(72,76,42,f===G?W:f,v)+`<path d="${p}" fill="none" stroke="${f}" stroke-width="4" stroke-linejoin="round"/>`,f)};
const skala=(n,v,min,max)=>{const x=20+104*(v-min)/(max-min);return K(`<defs><linearGradient id="g"><stop offset="0" stop-color="${B}"/><stop offset=".45" stop-color="${G}"/><stop offset=".7" stop-color="${O}"/><stop offset="1" stop-color="${R}"/></linearGradient></defs>`+kopf(n)+T(72,86,42,W,v.toFixed(1).replace('.',',')+'°')+`<rect x="20" y="106" width="104" height="12" rx="6" fill="url(#g)"/><rect x="${x-3}" y="99" width="6" height="26" rx="3" fill="${W}"/>`)};
const verlauf=[];
const linie=(n,v,e)=>{let p='';verlauf.forEach((y,i)=>p+=(i?'L':'M')+(16+i*112/39)+' '+(128-y));return K(kopf(n)+T(72,84,46,W,v)+`<path d="${p}L128 130L16 130Z" fill="${G}" opacity=".18"/><path d="${p}" fill="none" stroke="${G}" stroke-width="4"/>`)};
const GUT='#9ce430';
const lampe=(n,s,sym)=>{const [f,op,ink]=[[GUT,.1,GUT],[O,.85,'#1b1200'],[R,.85*blink(),W]][s];return `<svg viewBox="0 0 144 144"><rect width="144" height="144" rx="20" fill="#10151c"/><rect x="8" y="8" width="128" height="128" rx="15" fill="${f}" opacity="${op}"/><rect x="8" y="8" width="128" height="128" rx="15" fill="none" stroke="${f}" stroke-width="4"/><g transform="translate(39 20) scale(2.75)" fill="none" stroke="${ink}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${I[sym]}</g>${T(72,118,fit(n,86,26),ink,n)}</svg>`};
const schalter=(n,an,txt)=>K(`<rect x="34" y="18" width="76" height="10" rx="5" fill="${an?G:D}"/>${an?`<rect x="28" y="12" width="88" height="22" rx="11" fill="${G}" opacity=".22"/>`:''}`+T(72,80,fit(n,116,28),an?W:M,n)+T(72,112,22,an?G:M,txt),an?G:D,an?mische(G,.1):'#10151c');
const sch=(n,ja='an',nein='aus')=>`<g-k data-k="${n}" class=\"${t-(blitz[n]??-9)<2?'gedrueckt':''}\">${schalter(n,an[n],an[n]?ja:nein)}</g-k>`;
const boost=()=>{const v=vorrat,f=stufe(v),h=112*v/100,z=an.Boost;let p='';if(z)for(let i=0;i<4;i++){const y=128-((t*9+i*28)%112);if(y>128-h)p+=`<path d="M108 ${y+7}L117 ${y-3}L126 ${y+7}" fill="none" stroke="#0b0e13" stroke-width="4"/>`}return `<g-k data-k="Boost">${K(T(54,34,20,M,'Boost')+T(54,86,v>99.5?40:46,f===G?W:f,Math.round(v))+T(54,114,18,z?O:M,z?'zündet':v<99.5?'lädt auf':'voll')+`<rect x="104" y="16" width="26" height="112" rx="8" fill="${D}"/><rect x="104" y="${128-h}" width="26" height="${h}" rx="8" fill="${z?O:f}"/>`+p,z?O:f)}</g-k>`};
const modus=m=>K(kopf('Modus')+T(72,90,46,m==='SCM'?O:B,m)+['SCM','NAV'].map((x,i)=>`<rect x="${22+i*52}" y="104" width="48" height="20" rx="6" fill="${x===m?(m==='SCM'?O:B):D}"/>`+T(46+i*52,119,15,x===m?'#0b0e13':M,x)).join(''),m==='SCM'?O:B);
const schild=v=>{const f=stufe(v),s=[0,1,2,3].map(i=>{const a=-Math.PI*.75+i*Math.PI/2;return `<path d="${bogen(72,88,39,a+.1,a+Math.PI/2-.1)}" fill="none" stroke="${i===0&&v<60?R:f}" stroke-width="10" opacity="${i===0&&v<60?blink():1}"/>`}).join('');return K(kopf('Schilde')+s+T(72,98,28,W,v),f)};
const fps=[];
const zeit=s=>Math.floor(s/60)+':'+String(Math.floor(s%60)).padStart(2,'0');
let ber='Flug',unter={};for(const b in P)unter[b]=Object.keys(P[b])[0];
Object.assign(an,{'Auto-Seite':1,'G-Schutz':1,'Nähehilfe':1,Schwebehilfe:1,Stabil:1,Windhilfe:1,Flugkern:1,Versetzt:1,'Präzision':1,'Groß':1,Fenster:1,'Töne':1,Energie:1,Triebwerke:1,Waffenstrom:1,Schildstrom:1,'Türen':0,Helm:1,Gyro:1,Waffenmodus:1});
const L={};
const nav=b=>{const a=b===ber,k=Object.keys(P[b]),i=k.indexOf(unter[b]);return `<g-k data-n="${b}">${K(T(72,72,fit(b,112,29),a?'#0b0e13':W,b)+T(72,98,fit(unter[b]==='Körper'?'Vitals':unter[b],104,18),a?'#20300a':M,unter[b]==='Körper'?'Vitals':unter[b])+k.map((x,j)=>`<circle cx="${72+(j-(k.length-1)/2)*16}" cy="118" r="4.5" fill="${a?'#0b0e13':G}" opacity="${j===i?1:.28}"/>`).join(''),a?'#0b0e13':G,a?G:'#10151c')}</g-k>`};
const akt=(n,s,f)=>`<g-k data-a="${n}" class=\"${t-(blitz['a'+n]??-9)<3?'gedrueckt':''}\">${K(s&&I[s]?`<g transform="translate(42 22) scale(2.5)" fill="none" stroke="${f}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${I[s]}</g>`+T(72,118,fit(n,118,23),W,n):T(72,82,fit(n,114,29),W,n),f,t-(blitz['a'+n]??-9)<3?'#26331a':'#10151c')}</g-k>`;
const quant=()=>{const [n,d]=QP[SIM.q],v=Math.min(1,(t-SIM.qs)/d),f={aus:M,bereit:G,angekommen:G,'kühlt ab':O,'gleich da':O,'richtet aus':O}[n]||B;if(n==='bereit')return `<g-k data-q="1">${K(`<rect x="8" y="8" width="128" height="128" rx="15" fill="${G}" opacity="${.65+.35*blink()}"/>`+T(72,70,28,'#0b0e13','SPRUNG')+T(72,102,28,'#0b0e13','BEREIT'),G)}</g-k>`;
 const teil=n==='kühlt ab'?1-v:n==='aus'?0:n==='unterwegs'?(154-134*v)/154:n==='gleich da'?20*(1-v)/154:v;return `<g-k data-q="1">${K(kopf('Quantum')+`<circle cx="72" cy="90" r="37" fill="none" stroke="${D}" stroke-width="9"/>`+(teil>.01?`<path d="${bogen(72,90,37,-Math.PI/2,-Math.PI/2+Math.PI*1.999*teil)}" fill="none" stroke="${f}" stroke-width="9" stroke-linecap="round"/>`:'')+T(72,97,fit(n==='unterwegs'?zeit(154-134*v):n,54,24),n==='aus'?M:W,n==='unterwegs'?zeit(154-134*v):n),f)}</g-k>`};
let hn='',ht=0;const halt=(n,s)=>{const v=hn===n?Math.min(1,(t-ht)/15):0;return `<g-k data-h="${n}">${K((s&&I[s]?`<g transform="translate(42 22) scale(2.5)" fill="none" stroke="${R}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${I[s]}</g>`:'')+T(72,118,fit(n,118,23),W,v>=1?'ausgelöst':n)+(v?`<rect x="8" y="${136-128*v}" width="128" height="${128*v}" rx="14" fill="${R}" opacity=".45"/>`:''),R)}</g-k>`};
const klapp={Fahrwerk:['draußen','drin'],'Türen':['offen','zu'],Schloss:['zu','offen'],Ports:['gesperrt','frei']};
const WT={
 tempo:()=>linie('Tempo',L.tempo),schilde:()=>schild(L.s),schild_schwaechste:()=>balken('Schwächste',L.s<60?22:100),zustand:()=>balken('Hülle',L.h),wasserstoff:()=>balken('Wasserstoff',64),quantum:()=>balken('Quantum',82),boost_vorrat:()=>boost(),
 modus:()=>`<g-k data-k="Modus">${modus(an.Modus?'NAV':'SCM')}</g-k>`,waffen_bereit:()=>wert('Waffen','4 / 4','bereit'),taeuschkoerper:()=>wert('Täuschkörper',L.g?12:24,'werfen'),stoerer:()=>wert('Störkörper',6,'werfen'),
 hoehe:()=>wert('Höhe','12,4','km'),radarhoehe:()=>wert('Radarhöhe','1.234','m'),steigrate:()=>wert('Steigrate','+18','m/s'),g_kraft:()=>wert('G-Kraft',(L.g?6.2+Math.sin(t*.2):1).toFixed(1).replace('.',','),'g',L.g?O:W),gelandet:()=>wert('Gelandet','nein',''),
 kompass:()=>{const h=(274+12*Math.sin(t*.04)+360)%360,w=-h*Math.PI/180-Math.PI/2;return K(kopf('Kompass')+`<circle cx="72" cy="90" r="36" fill="none" stroke="${D}" stroke-width="7"/><circle cx="${72+36*Math.cos(w)}" cy="${90+36*Math.sin(w)}" r="8" fill="${R}"/>`+T(72,99,26,W,Math.round(h)+'°'))},
 dichte:()=>wert('Luftdichte','1,20','kg/m³'),strom_kraftwerke:()=>balken('Kraftwerk',76),strom_kuehler:()=>balken('Kühler',58),umsatz_monat:()=>wert('Ergebnis Woche','+8,4 M','aUEC',G),schiff:()=>wert('Letztes Schiff','Gladius',''),server_fps:()=>wert('Server',28,'FPS'),
 arbeitsmodus:()=>wert('Aufgabe',ber==='Arbeit'?unter.Arbeit:unter.Flug==='Kampf'?'Waffen':'Flug','',O),gesundheit:()=>balken('Gesundheit',L.g?34:100),puls:()=>puls(L.g?134:72),sauerstoff:()=>ring('Sauerstoff',L.g?41:100,(L.g?41:100)+' %'),
 koerpertemperatur:()=>skala('Körper',L.g?38.4:36.5,34,40),hunger:()=>balken('Sättigung',69),durst:()=>balken('Durst',L.g?17:33),rausch:()=>wert('Rausch','nüchtern',''),aussentemperatur:()=>skala('Außen',21,-60,80),druck:()=>wert('Druck','1.013','hPa'),
 strahlung:()=>ring('Strahlung',L.g?62:4,L.g?62:4,L.g?O:G),atemluft:()=>wert('Luft',L.g?'giftig':'gut',L.g?'Helm auf!':'atembar',L.g?R:G),schwerkraft:()=>wert('Schwerkraft','1,00','g'),straftat:()=>wert('CrimeStat',L.g?2:0,L.g?'gesucht':'',L.g?R:G),
 konto:()=>wert('Kontostand','27,1 M','aUEC'),umsatz:()=>wert('Ergebnis heute','+1,2 M','aUEC',G),bauplaene:()=>ring('Baupläne',46,412,G),neu:()=>wert('Neu heute','+3','Baupläne',G),raffinerie:()=>ring('Raffinerie',100-L.r/9,zeit(L.r),G),'contested:Contested Zones':()=>ring('Exec-Hangar',70-L.r/20,zeit(L.r*1.7),O),auftrag:()=>wert('Auftrag','3 / 4','Ziele'),auftrag_fortschritt:()=>wert('Auftrag','3 / 4','Ziele'),'version:Profil 5.7.0':()=>wert('Version','5.13','aktuell')};
const WARNUNG={warn_hit:2,warn_misl:1,warn_shld:2};
const zeichne=x=>{if(!x)return `<svg viewBox="0 0 144 144"><rect width="144" height="144" rx="20" fill="#141920"/></svg>`;const [n,a,k,s]=x;
 if(a==='v')return (WT[k]||(()=>wert(n,'?','')))();if(a==='w')return lampe(nm(n).toUpperCase(),L.g?WARNUNG[k]||0:0,s);if(a==='s')return sch(n,...(klapp[n]||[]));if(a==='l')return K(T(72,66,fit(n,116,25),W,n)+`<circle cx="72" cy="100" r="13" fill="${G}" opacity=".25"/><circle cx="72" cy="100" r="7" fill="${G}"/>`,D);if(a==='q')return quant();if(a==='f')return `<g-k data-f="1">${K(kopf('Farbe')+FARBEN.map(([,f],i)=>`<circle cx="${72+30*Math.cos(i/FARBEN.length*6.283-1.57)}" cy="${78+30*Math.sin(i/FARBEN.length*6.283-1.57)}" r="${i===fa?10:6}" fill="${f}" opacity="${i===fa?1:.55}"/>`).join('')+T(72,130,fit(FARBEN[fa][0],112,18),W,FARBEN[fa][0]))}</g-k>`;if(a==='g')return halt(n,s);return akt(n,s,a==='g'?R:G)};
const reit={},zoom={v:0,p:0,r:0},stell={};
const FR=(inh,f,g,i)=>{const r=GR[g][1];return `<g-k data-d="${g}"><svg viewBox="0 0 200 100"><rect width="200" height="100" fill="#0d1218"/><rect x="0" y="10" width="4" height="80" rx="2" fill="${f}"/>${T(14,22,fit(r[i][0],166-r.length*13,17),GR[g][0]==='r'?G:M,r[i][0],'start')}${r.length>1?r.map((_,j)=>`<circle cx="${188-(r.length-1-j)*13}" cy="16" r="4" fill="${j===i?f:D}"/>`).join(''):''}${inh}</svg></g-k>`};
const sym=(n,x,y,w,f)=>`<svg x="${x}" y="${y}" width="${w}" height="${w}" viewBox="${CIG[n][0]}" color="${f}"><g fill="currentColor">${CIG[n][1]}</g></svg>`;
const schildchen=(c,x,y,w,f)=>sym('stern0',x,y,w,f)+(c?sym('stern'+c,x,y,w,f):'');
const gross=(x,f=W,e='')=>T(14,62,fit(x,174,36),f,x,'start')+(e?T(14,87,fit(e,172,18),M,e,'start'):'');
const mini=(n,v)=>[...n].map((x,i)=>{const y=40+i*(60/n.length),f=stufe(v[i]);return T(14,y+4,16,W,x,'start')+`<rect x="92" y="${y-8}" width="62" height="12" rx="6" fill="${D}"/><rect x="92" y="${y-8}" width="${Math.max(6,62*v[i]/100)}" height="12" rx="6" fill="${f}"/>`+T(190,y+4,16,f===G?W:f,v[i],'end')}).join('');
const ORT=[['Seraphim','Station · Crusader'],['Crusader','Planet · Stanton'],['Stanton','Sternsystem']];
const kursband=h=>{let s='';const n={0:'N',45:'NO',90:'O',135:'SO',180:'S',225:'SW',270:'W',315:'NW'};for(let d=-60;d<=60;d++){const w=((Math.round(h)+d)%360+360)%360;if(w%15===0){const x=100+(Math.round(h)+d-h)*1.5;s+=`<rect x="${x-1}" y="64" width="2" height="${n[w]?14:8}" fill="${M}"/>`+(n[w]?T(x,96,17,G,n[w]):'')}}return T(100,54,30,W,Math.round(h)+'°')+s};
const FARBEN=[['Grün','#9ce430'],['Blau','#5bb8ff'],['Türkis','#2fe0c8'],['Violett','#b794ff'],['Pink','#ff7ac8'],['Weiß','#eef2f6'],['Bernstein','#e77e23']];let fa=0;
const faerbe=n=>{fa=n%FARBEN.length;G=FARBEN[fa][1];O=FARBEN[fa][0]==='Bernstein'?'#ffd23f':'#ffb02e';document.querySelectorAll('[data-c]').forEach((e,i)=>e.setAttribute('aria-pressed',i===fa));malen()};
const SIM={q:0,qs:0,auftrag:'',seit:0,boden:0,schiff:'',spiel:'',betreten:0};
const QP=[['aus',60],['lädt',70],['geladen',35],['bereit',90],['richtet aus',25],['unterwegs',160],['gleich da',45],['angekommen',30],['kühlt ab',70]];
const reise=()=>{const [n,d]=QP[SIM.q],v=Math.min(1,(t-SIM.qs)/d),bar=(x,y,w,p,f)=>`<rect x="${x}" y="${y}" width="${w}" height="12" rx="6" fill="${D}"/><rect x="${x}" y="${y}" width="${Math.max(0,w*p)}" height="12" rx="6" fill="${f}"/>`;
 const flug=(rest,f)=>T(14,52,fit('Hurston',100,28),W,'Hurston','start')+T(188,54,32,f,zeit(rest),'end')+bar(14,64,174,n==='gleich da'?.8+.2*v:.8*v,f)+T(14,95,16,M,[`noch ${Math.round(42*(1-v))} Mio. km`,'Tempo 0,20 c',''][zoom.r]||'','start')+`<path d="M${14+174*(n==='gleich da'?.8+.2*v:.8*v)} 60l7 10l-7 10z" fill="${W}"/>`;
 return FR({aus:()=>gross('Antrieb aus',M,'NAV-Modus einschalten'),'lädt':()=>T(14,50,20,B,'lädt','start')+T(188,50,24,W,Math.round(v*100)+' %','end')+bar(14,60,84,Math.min(1,v*2),B)+bar(104,60,84,Math.max(0,v*2-1),B)+T(14,93,16,M,'laden','start')+T(104,93,16,M,'ausrichten','start'),
  geladen:()=>gross('Geladen',W,'jetzt Ziel wählen'),bereit:()=>`<rect x="104" y="30" width="88" height="62" rx="10" fill="${G}" opacity="${.65+.35*blink()}"/>`+T(148,57,19,'#0b0e13','SPRUNG')+T(148,80,19,'#0b0e13','BEREIT')+T(14,58,fit('Hurston',84,27),W,'Hurston','start')+T(14,86,18,G,'2:14 min','start'),
  'richtet aus':()=>T(14,58,27,W,'Hurston','start')+T(14,86,20,O,'richtet aus …','start')+`<circle cx="166" cy="62" r="22" fill="none" stroke="${D}" stroke-width="6"/><path d="${bogen(166,62,22,t*.4,t*.4+1.6)}" fill="none" stroke="${O}" stroke-width="6"/>`,
  unterwegs:()=>flug(134*(1-v)+20,B),'gleich da':()=>flug(20*(1-v),O),angekommen:()=>`<rect x="4" y="28" width="196" height="72" fill="${G}" opacity="${.15+.2*blink()}"/>`+gross('Hurston',W,'angekommen'),'kühlt ab':()=>T(14,56,21,O,'kühlt ab','start')+T(188,56,26,W,Math.round((1-v)*100)+' %','end')+bar(14,68,174,1-v,O)}[n](),{aus:D,bereit:G,angekommen:G,'kühlt ab':O,'gleich da':O,'richtet aus':O}[n]||B,'ort',1)};
const qschritt=n=>{SIM.q=n%QP.length;SIM.qs=t;if(SIM.q===1)reit.ort=1;if(SIM.q===0)reit.ort=0;if(SIM.q===7)SIM.betreten=1};
const INFO={
 pilot:i=>{const c=L.g?3:0,f=c>=3?R:c?O:G,ruhe=!L.g&&ber!=='Arbeit';
  if(i===0&&zoom.p)return FR(T(188,24,0,W,'')+T(14,52,24,c?f:W,'CrimeStat '+(c||0),'start')+[0,1,2,3,4,5].map(j=>`<rect x="${14+j*29.5}" y="64" width="26" height="22" rx="5" fill="${j<=c?[G,O,O,R,R,R][j]:D}" opacity="${j===c&&c?blink():1}"/>`+T(27+j*29.5,81,15,j<=c?'#0b0e13':M,j)).join(''),f,'pilot',i);
  if(i===0)return FR(T(14,58,fit('Xharig',112,34),W,'Xharig','start')+T(14,86,20,f,c?'gesucht':'CS 0','start')+`<circle cx="160" cy="62" r="31" fill="${f}" opacity="${c?.12+.2*blink():.1}"/>`+schildchen(c,134,32,52,f),f,'pilot',i);
  if(i===1)return FR(`<rect x="4" y="28" width="196" height="72" fill="${ruhe?B:O}" opacity="${ruhe?.1:.08+.06*blink()}"/>`+sym('uee',12,36,52,W)+T(74,56,30,W,'UEE','start')+(ruhe?sym('ruhe',73,68,20,B)+T(97,85,18,B,'Waffenruhe','start'):T(74,86,fit('Waffen frei',112,20),O,'Waffen frei','start'))+schildchen(c,158,32,32,f),ruhe?B:O,'pilot',i);
  return FR(ber==='Zu Fuß'?gross('Zu Fuß',W,'kein Sitz'):gross('Pilot',W,'Platz 1 · Flugmodus'),G,'pilot',i)},
 ort:i=>{if(i===1)return reise();
  const o=ORT[zoom.v],neu=SIM.betreten>0;
  return FR((neu?`<rect x="4" y="28" width="196" height="72" fill="${G}" opacity="${.1+.12*blink()}"/>`:'')+`<path d="M20 80V42" stroke="${D}" stroke-width="2"/>`+[0,1,2].map(j=>`<circle cx="20" cy="${80-j*19}" r="${j===zoom.v?7:4}" fill="${j===zoom.v?G:M}"/>`).join('')+T(38,60,fit(o[0],152,32),W,o[0],'start')+(neu?T(38,86,18,G,'betreten','start'):zoom.v===0&&!L.g?sym('ruhe',37,70,18,B)+T(59,86,17,B,'Waffenruhe','start'):T(38,86,17,M,o[1],'start')),G,'ort',i)},
 auftrag:i=>{const k=SIM.auftrag;
  if(k==='kein')return FR(T(100,64,25,M,'kein Auftrag'),D,'auftrag',i);
  if(k==='neu'||k==='erledigt'||k==='fertig'){const [x,y,f]={neu:['Neues Ziel','Bergungsteam finden',O],erledigt:['Ziel erledigt','3 von 4',G],fertig:['Auftrag fertig','+84.000 aUEC',G]}[k];return FR(`<rect x="10" y="30" width="182" height="62" rx="10" fill="${f}" opacity="${.75+.25*blink()}"/>`+T(101,60,fit(x,160,27),'#0b0e13',x)+T(101,82,17,'#0b0e13',y),f,'auftrag',i)}
  const eng=k==='knapp',f=eng?R:G,rest=eng?'0:48':'12:40';
  if(i===0)return FR(T(14,52,fit('Kopfgeld mittel',174,26),W,'Kopfgeld mittel','start')+[0,1,2,3].map(j=>`<rect x="${14+j*25}" y="68" width="21" height="16" rx="5" fill="${j<3?G:D}"/>`).join('')+T(188,87,27,f===R?R:W,rest,'end'),f,'auftrag',i);
  const z='Finde das    Bergungsteam',n=Math.min(z.length,Math.floor((t-SIM.seit)/1.2)),x=z.slice(0,Math.max(0,n));return FR(T(14,52,23,W,x.slice(0,13),'start')+T(14,80,23,W,x.slice(13),'start')+(n<z.length||blink()>.6?`<rect x="${Math.min(184,16+(n>13?n-13:Math.min(n,9))*12)}" y="${n>13?62:34}" width="9" height="20" fill="${O}"/>`:''),O,'auftrag',i)},
 instr:i=>{const h=(274+12*Math.sin(t*.04)+360)%360,g=(L.g?6.2+Math.sin(t*.2):1),bo=SIM.boden;
  if(bo&&i!==4)return FR(`<rect x="4" y="28" width="196" height="72" fill="${R}" opacity="${.25+.45*blink()}"/>`+T(14,62,fit('BODEN',98,30),W,'BODEN','start')+T(188,62,28,W,'84 m','end')+T(14,88,18,W,'Aufprall in 4 s','start'),R,'instr',i);
  return FR([()=>[['Kurs',Math.round(h)+'°'],['Tempo',L.tempo],['Höhe','12,4'],['Steig','+18'],['Luft','1,20'],['G',g.toFixed(1).replace('.',',')]].map(([n,v],j)=>T(14+(j%3)*62,(j<3?44:80),13,M,n,'start')+T(14+(j%3)*62,(j<3?62:97),fit(v,50,20),W,v,'start')).join(''),()=>kursband(h),
   ()=>T(14,66,42,W,L.tempo,'start')+T(14,88,16,M,'m/s · Limit 480','start')+`<path d="${verlauf.map((y,j)=>(j?'L':'M')+(112+j*76/39)+' '+(88-y*1.1)).join('')}" fill="none" stroke="${G}" stroke-width="4"/>`,
   ()=>T(14,62,36,W,'12,4','start')+T(90,62,18,M,'km','start')+T(14,88,18,G,'▲ 18 m/s','start')+`<rect x="150" y="34" width="10" height="56" rx="5" fill="${D}"/><rect x="142" y="${52+6*Math.sin(t*.06)}" width="26" height="6" rx="3" fill="${G}"/>`+T(174,42,12,M,'20','start')+T(174,90,12,M,'0','start'),
   ()=>T(14,62,36,W,'1,20','start')+T(90,62,16,M,'kg/m³','start')+`<rect x="14" y="74" width="174" height="12" rx="6" fill="${D}"/><rect x="14" y="74" width="168" height="12" rx="6" fill="${B}"/>`+T(188,62,18,B,'dicht','end'),
   ()=>T(14,62,38,g>5?O:W,g.toFixed(1).replace('.',','),'start')+T(80,62,18,M,'g','start')+T(188,62,17,M,'höchste '+(L.g?'7,4':'2,1'),'end')+`<defs><linearGradient id="gg"><stop offset="0" stop-color="${G}"/><stop offset=".55" stop-color="${O}"/><stop offset="1" stop-color="${R}"/></linearGradient></defs><rect x="14" y="76" width="174" height="12" rx="6" fill="url(#gg)"/><rect x="${14+168*g/12}" y="70" width="6" height="24" rx="3" fill="${W}"/>`][i](),i===5&&g>5?O:G,'instr',i)},
 schiff:i=>{const k=SIM.schiff;if(k==='kein')return FR(T(100,64,25,M,'kein Schiff'),D,'schiff',i);
  const weg=k==='weg',laed=k==='laed',v=weg?0:laed?Math.min(100,(t*1.5)%140):L.s,sf=weg?R:laed?B:stufe(v),seiten=weg?[0,0,0,0]:laed?[v,v*.8,v*.9,v*.7]:[v<60?22:v,v,v,v],tief=k==='leer',tw=tief?9:64;
  const kreis=(x,y,r,d)=>seiten.map((w,j)=>{const a0=-Math.PI*.75+j*Math.PI/2+.1,a1=a0+Math.PI/2-.2,f=w<25?R:w<60?O:laed?B:G;return `<path d="${bogen(x,y,r,a0,a1)}" fill="none" stroke="${D}" stroke-width="${d}"/>`+(w>1?`<path d="${bogen(x,y,r,a0,a0+(a1-a0)*Math.min(1,w/100))}" fill="none" stroke="${f}" stroke-width="${d}" opacity="${w<25?blink():1}"/>`:'')}).join('');
  const pfeil=(x,y,m,f)=>`<path d="M${x} ${y-13*m}L${x+10*m} ${y+10*m}L${x} ${y+4*m}L${x-10*m} ${y+10*m}Z" fill="${f}"/>`;
  const wand=weg?`<rect x="4" y="0" width="4" height="100" fill="${R}" opacity="${blink()}"/><rect x="194" y="0" width="6" height="100" fill="${R}" opacity="${blink()}"/>`:'';
  return FR(wand+[()=>kreis(34,56,22,6)+pfeil(34,56,.9,stufe(L.h))+T(66,50,fit('Gladius',122,30),W,'Gladius','start')+[['Sch',weg?'weg':Math.round(v),sf],['Hül',L.h,stufe(L.h)],['H₂',tw,stufe(tw)],['Q',82,G]].map(([n,w,f],j)=>T(66+j*33,70,12,M,n,'start')+T(66+j*33,91,fit(w,27,18),f===G?W:f,w,'start')).join(''),
   ()=>kreis(46,60,31,8)+`<circle cx="46" cy="60" r="20" fill="none" stroke="${D}" stroke-width="5"/><path d="${bogen(46,60,20,-Math.PI/2,-Math.PI/2+Math.PI*1.999*L.h/100)}" fill="none" stroke="${stufe(L.h)}" stroke-width="5"/>`+pfeil(46,60,.8,W)+T(92,48,15,M,'Schild','start')+T(188,50,weg?fit('weg',50,22):27,sf===G?W:sf,weg?'weg':Math.round(v),'end')+T(92,72,15,M,'Hülle','start')+T(188,74,27,stufe(L.h)===G?W:stufe(L.h),L.h,'end')+T(92,94,15,weg?R:laed?B:v<60?O:M,weg?'ausgefallen':laed?'lädt auf':v<60?'vorn schwach':'rundum gut','start'),
   ()=>[['Wasserstoff',tw],['Quantum',82]].map(([n,w],j)=>T(14,46+j*36,15,M,n,'start')+(w<20?`<rect x="102" y="${33+j*36}" width="42" height="17" rx="8" fill="${R}" opacity="${blink()}"/>`+T(123,46+j*36,12,W,'LEER'):'')+T(188,48+j*36,23,w<20?R:W,w+' %','end')+`<rect x="14" y="${52+j*36}" width="174" height="10" rx="5" fill="${D}"/><rect x="14" y="${52+j*36}" width="${174*w/100}" height="10" rx="5" fill="${stufe(w)}"/>`).join(''),
   ()=>T(14,48,15,M,'Gruppe','start')+T(14,82,fit('Alle Waffen',90,26),W,'Alle','start')+[['Täusch',L.g?12:24],['Stör',6]].map(([n,w],j)=>T(124+j*46,48,14,M,n)+T(124+j*46,84,32,W,w)).join('')][i](),weg||tief?R:stufe(v),'schiff',i)},
 fps:i=>{const f=L.f<30?R:L.f<50?O:G,k=SIM.spiel;
  if(i===3||k)return FR(({laden:()=>T(14,62,30,B,'Lädt …','start')+`<rect x="14" y="76" width="174" height="11" rx="5" fill="${D}"/><rect x="${14+(t*6)%130}" y="76" width="44" height="11" rx="5" fill="${B}"/>`,menue:()=>gross('Menü',W,'Werte pausieren'),aus:()=>gross('Spiel aus',M,'wartet auf Star Citizen')}[k]||(()=>gross('Im Spiel',G,'Server 28 FPS · 34 ms')))(),k==='aus'?D:k?B:G,'fps',i);
  return FR([()=>T(14,70,50,f===G?W:f,L.f,'start')+T(14,92,15,M,'min '+Math.min(...fps)+' · max '+Math.max(...fps),'start')+`<path d="${fps.map((y,j)=>(j?'L':'M')+(98+j*90/39)+' '+(88-y*.62)).join('')}" fill="none" stroke="${f}" stroke-width="4"/>`,()=>mini(['CPU','GPU','Speicher'],[L.g?97:74,68,75]).replaceAll(R,G),()=>T(14,62,36,W,'34','start')+T(62,62,17,M,'ms','start')+T(188,62,36,G,'28','end')+T(14,88,16,M,'Ping','start')+T(188,88,16,M,'Server-FPS','end')][i](),i?G:f,'fps',i)},
 vk:i=>FR([()=>gross('27,1 M',W,'heute +1,2 M'),()=>gross(zeit(L.r*1.7),O,'bis er öffnet'),()=>gross(zeit(L.r),W,'Laranit fertig'),()=>gross('Alles bereit',G,'Spiel erkannt')][i](),i===1?O:G,'vk',i)};
const WAHL={Feinde:['Gladius','Cutlass','Buccaneer'],'Im Blick':['Gladius','Hull C'],Unterziel:['Antrieb','Schild','Waffe'],Fernturm:['Turm 1','Turm 2','Turm 3'],Waffe:['P4-AR','Arclight','Messer']};
const regelt=(g,i)=>{const w=WAHL[GR[g][1][i][0]];if(w){const n=((Math.round(((stell[g+i]??(stell[g+i]=0)))/10)%w.length)+w.length)%w.length;return FR(T(100,64,fit(w[n],122,30),W,w[n])+T(20,66,38,G,'‹')+T(180,66,38,G,'›')+T(100,90,16,M,(n+1)+' von '+w.length),G,g,i)}const k=g+i,v=stell[k]??(stell[k]=40+(k.length*17)%45);return FR(T(100,62,38,W,v)+T(22,64,38,G,'−')+T(178,64,38,G,'+')+`<rect x="14" y="76" width="174" height="14" rx="7" fill="${D}"/><rect x="14" y="76" width="${174*v/100}" height="14" rx="7" fill="${G}"/>`,G,g,i)};
const reglerbild=g=>{const i=reit[g]??(reit[g]=0);return GR[g][0]==='r'?regelt(g,i):INFO[g](i)};
const setz=(id,a)=>{const e=document.getElementById(id);while(e.children.length<a.length)e.appendChild(document.createElement('div'));a.forEach((h,i)=>{const c=e.children[i];if(c.alt!==h){const hatte=c.contains(document.activeElement);c.innerHTML=h;c.alt=h;if(hatte){marken();c.querySelector('g-k')?.focus({preventScroll:true})}}})};
function malen(){
 if(an.Boost){vorrat=Math.max(0,vorrat-2.2);if(vorrat<=0)an.Boost=0}else vorrat=Math.min(100,vorrat+.9);
 const g=lage==='gefahr';L.g=g;L.tempo=Math.round(g?420+90*Math.sin(t*.13):216+14*Math.sin(t*.05));L.s=g?Math.round(38+18*Math.sin(t*.07)):100;L.h=g?71:100;L.f=Math.round((g?41:68)+6*Math.sin(t*.21));L.r=754-t/10%754;
 verlauf.push(4+(L.tempo-(g?330:202))*(g?.16:.9));if(verlauf.length>40)verlauf.shift();fps.push(L.f);if(fps.length>40)fps.shift();
 if(SIM.q&&SIM.q!==3&&t-SIM.qs>=QP[SIM.q][1])qschritt(SIM.q+1);if(SIM.betreten)SIM.betreten=(SIM.betreten+1)%60;
 const q=P[ber][unter[ber]],b=Object.keys(P),aus=[];q.z.forEach((r,i)=>{aus.push(nav(b[i]));r.forEach(x=>aus.push(zeichne(x)));aus.push(zeichne(FEST[i]))});
 setz('t',aus);setz('s',q.r.map(reglerbild));const ort=nm(ber)+' › '+(ber==='Zu Fuß'&&unter[ber]==='Körper'?'Vitals':nm(unter[ber])),titel=document.getElementById('wo');if(titel.textContent!==ort)titel.textContent=ort;t++}
// only areas and pages of the layout: the names also come from the address
const geh=(b,u)=>{if(!Object.hasOwn(P,b)||(u&&!Object.hasOwn(P[b],u)))return;ber=b;if(u)unter[b]=u;malen()};
function tippe(k,x){const d=k.dataset;
 if(d.n){if(d.n===ber){const x=Object.keys(P[ber]);unter[ber]=x[(x.indexOf(unter[ber])+1)%x.length]}ber=d.n}
 if(d.f)faerbe(fa+1);if(d.h){hn=d.h;ht=t}if(d.q)qschritt([0,3].includes(SIM.q)?SIM.q+1:0);
 if(d.k){an[d.k]=an[d.k]?0:1;blitz[d.k]=t}if(d.a)blitz['a'+d.a]=t;if(d.d){const r=k.getBoundingClientRect(),p=(x-r.left)/r.width,n=GR[d.d][1].length,i=reit[d.d],z=p<.3?-1:p>.7?1:0;if(!z)reit[d.d]=(i+1)%n;else if(GR[d.d][0]==='r')stell[d.d+i]=Math.max(0,Math.min(100,stell[d.d+i]+z*10));else if(d.d==='ort'&&i===0)zoom.v=Math.max(0,Math.min(2,zoom.v+z));else if(d.d==='ort')zoom.r=(zoom.r+2+z)%2;else if(d.d==='pilot'&&i===0)zoom.p=1-zoom.p;else reit[d.d]=(i+z+n)%n}malen();marken()}
const marken=()=>document.querySelectorAll('#deck g-k').forEach(k=>{if(k.hasAttribute('tabindex'))return;k.setAttribute('tabindex','0');k.setAttribute('role','button');k.setAttribute('aria-label',(k.textContent||'').trim()||nm('Taste'))});
document.addEventListener('pointerdown',e=>{const k=e.target.closest('g-k');if(k){tippe(k,e.clientX);nachziehen()}});
// Enter and Space press a key (held as long as the key is), the arrow keys turn a dial.
document.addEventListener('keydown',e=>{const k=e.target.closest&&e.target.closest('g-k');if(!k)return;
 const wo={Enter:.5,' ':.5}[e.key]??(k.dataset.d?{ArrowLeft:.1,ArrowRight:.9}[e.key]:undefined);if(wo===undefined)return;e.preventDefault();if(e.repeat&&wo===.5)return;
 const platz=[...k.parentNode.parentNode.children].indexOf(k.parentNode),reihe=k.parentNode.parentNode.id,r=k.getBoundingClientRect();tippe(k,r.left+r.width*wo);nachziehen();document.getElementById(reihe)?.children[platz]?.querySelector('g-k')?.focus({preventScroll:true})});
addEventListener('keyup',e=>{if(e.key==='Enter'||e.key===' ')hn=''});
addEventListener('pointerup',()=>{hn=''});
document.querySelectorAll('[data-g]').forEach(b=>b.onclick=()=>geh(...b.dataset.g.split('/')));
document.querySelectorAll('[data-l]').forEach(b=>b.onclick=()=>{lage=b.dataset.l;document.querySelectorAll('[data-l]').forEach(x=>x.setAttribute('aria-pressed',x===b))});
const h=decodeURIComponent(location.hash.slice(1)).split('/');geh(h[0],h[1]);if(h[2])lage='gefahr';
for(let i=0;i<40;i++)malen();
const deck=document.getElementById('deck');['Werte','Was zählt','Schalter','Aktionen'].forEach((n,i)=>{const d=document.createElement('div');d.className='reihe tx';d.dataset.t=n;d.textContent=nm(n);deck.appendChild(d);const lege=()=>{const c=document.getElementById('t').children[i*9].getBoundingClientRect(),o=deck.getBoundingClientRect();d.style.top=(c.top-o.top+c.height/2-9)+'px'};lege();addEventListener('resize',lege)});
const LAGEN=[['Ort',[['Station',()=>INFO.ort(0)],['Drehen: Planet',()=>{zoom.v=1;return INFO.ort(0)}],['Drehen: Sternsystem',()=>{zoom.v=2;return INFO.ort(0)}],['gerade betreten',()=>{SIM.betreten=1;return INFO.ort(0)}]]],
 ['Reise',QP.map(([n,d],j)=>[n,()=>{SIM.q=j;SIM.qs=t-d*(.55+.1*Math.sin(t*.05));return reise()}])],
 ['Schiff',[['Schiff',()=>INFO.schiff(0)],['Abwehr',()=>INFO.schiff(1)],['Tank',()=>INFO.schiff(2)],['Waffen',()=>INFO.schiff(3)],['Schild weg',()=>{SIM.schiff='weg';return INFO.schiff(0)}],['Schild weg, Abwehr',()=>{SIM.schiff='weg';return INFO.schiff(1)}],['Schild lädt auf',()=>{SIM.schiff='laed';return INFO.schiff(1)}],['Tank fast leer',()=>{SIM.schiff='leer';return INFO.schiff(2)}],['kein Schiff',()=>{SIM.schiff='kein';return INFO.schiff(0)}]]],
 ['Pilot',[['Pilot',()=>INFO.pilot(0)],['Drehen: Leiter',()=>{zoom.p=1;return INFO.pilot(0)}],['Gesetz',()=>INFO.pilot(1)],['Sitz',()=>INFO.pilot(2)],['gesucht',()=>{L.g=1;return INFO.pilot(0)}],['Waffen frei',()=>{L.g=1;return INFO.pilot(1)}]]],
 ['Auftrag',[['Auftrag',()=>INFO.auftrag(0)],['Ziel tippt sich',()=>{SIM.seit=t-t%70;return INFO.auftrag(1)}],['neues Ziel',()=>{SIM.auftrag='neu';return INFO.auftrag(0)}],['Ziel erledigt',()=>{SIM.auftrag='erledigt';return INFO.auftrag(0)}],['Auftrag fertig',()=>{SIM.auftrag='fertig';return INFO.auftrag(0)}],['Zeit wird knapp',()=>{SIM.auftrag='knapp';return INFO.auftrag(0)}],['kein Auftrag',()=>{SIM.auftrag='kein';return INFO.auftrag(0)}]]],
 ['Instrumente',[...['Alles','Kurs','Tempo','Höhe','Luft','G-Kraft'].map((n,j)=>[n,()=>INFO.instr(j)]),['Bodenwarnung',()=>{SIM.boden=1;return INFO.instr(3)}]]],
 ['FPS',[...['FPS','Last','Netz','Spiel'].map((n,j)=>[n,()=>INFO.fps(j)]),['Spiel lädt',()=>{SIM.spiel='laden';return INFO.fps(0)}],['Menü',()=>{SIM.spiel='menue';return INFO.fps(0)}],['Spiel aus',()=>{SIM.spiel='aus';return INFO.fps(0)}]]]];
const tafel=document.getElementById('tafel');tafel.innerHTML=LAGEN.map(([n,l])=>`<p class="tx" data-kopf="1">${nm(n)}</p><div class="lagen">${l.map(([x])=>`<div><div class="lage"></div><div data-unter="1">${nm(x)}</div></div>`).join('')}</div>`).join('');
const tafelmalen=()=>{const r={...SIM},z={...zoom},g=L.g,e=document.querySelectorAll('.lage');let j=0;for(const [,l] of LAGEN)for(const [,f] of l){Object.assign(SIM,r);Object.assign(zoom,{v:0,p:0,r:0});L.g=0;SIM.auftrag=SIM.schiff=SIM.spiel='';SIM.boden=SIM.betreten=0;e[j++].innerHTML=f().replaceAll('g-k','span')}Object.assign(SIM,r);Object.assign(zoom,z);L.g=g};
document.getElementById('springen').onclick=()=>qschritt(1);
const fl=document.getElementById('farben');FARBEN.forEach(([n,f],i)=>{const b=document.createElement('button');b.dataset.c=i;b.className='tx farbknopf';b.textContent=nm(n);b.style.borderLeft='10px solid '+f;b.setAttribute('aria-pressed',i===0);b.onclick=()=>faerbe(i);fl.appendChild(b)});

// The values move by themselves only while the deck is on screen and no reduced motion is asked for.
const ruhig=matchMedia('(prefers-reduced-motion: reduce)');let sichtbar=true,uhr=0;
const nachziehen=()=>{malen();tafelmalen();marken()};
let steht=false;const halter=document.getElementById('anhalten');halter.hidden=ruhig.matches;halter.addEventListener('click',()=>{steht=!steht;halter.setAttribute('aria-pressed',steht);takt()});
const takt=()=>{const soll=sichtbar&&!steht&&!ruhig.matches&&!document.hidden;if(soll&&!uhr)uhr=setInterval(nachziehen,100);if(!soll&&uhr){clearInterval(uhr);uhr=0}};
if('IntersectionObserver'in window)new IntersectionObserver(l=>{sichtbar=l.some(x=>x.isIntersecting);takt()}).observe(document.getElementById('buehne'));
ruhig.addEventListener?.('change',takt);document.addEventListener('visibilitychange',takt);
document.querySelectorAll('[data-g],[data-l],#farben button').forEach(b=>b.addEventListener('click',nachziehen));
tafelmalen();marken();takt();
// For the pictures of the start page: the deck alone, with the page, the colour and the state from the address.
const bild=new URLSearchParams(location.search);
if(bild.has('bild')){document.body.classList.add('nur-deck');const s=(bild.get('seite')||'Flug/Flug').split('/');geh(s[0],s[1]);const farbe=Number(bild.get('farbe'));if(Number.isInteger(farbe)&&farbe>=0)faerbe(farbe);dispatchEvent(new Event('resize'));marken()}
})();
