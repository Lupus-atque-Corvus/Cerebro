// Ablauf der Demo. Die Oberfläche auf dem Display kommt aus der Firmware (cerebro-core als WebAssembly);
// hier steht nur, was sonst Firmware, WLAN und Auswertung tun, mit erfundenen Beispieldaten.
(async () => {
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const reduced = matchMedia('(prefers-reduced-motion:reduce)').matches;
const wait = ms => new Promise(r => setTimeout(r, ms));
const pad2 = n => String(n).padStart(2, '0');

// ---------- Beispieldaten, Termine relativ zu heute
const now = () => new Date();
const inDays = n => { const d = now(); d.setHours(12, 0, 0, 0); d.setDate(d.getDate() + n); return d; };
const iso = d => `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
// Die Uhr der Demo startet um 8:05, damit die Beispieltermine immer noch vor einem liegen.
const bootAt = Date.now();
const demoTime = () => { const d = now(); d.setHours(8, 5, 0, 0); return new Date(+d + Math.min(Date.now() - bootAt, 6 * 36e5)); };
const clock = () => `${pad2(demoTime().getHours())}:${pad2(demoTime().getMinutes())}`;
const dayName = d => d.toLocaleDateString('de-DE', { weekday: 'long' });
const dayShort = d => `${pad2(d.getDate())}.${pad2(d.getMonth() + 1)}.`;
const nextWeekday = wd => { let n = (wd - now().getDay() + 7) % 7; return inDays(n || 7); };
let uid = 0;
const task = (text, due) => ({ id: ++uid, text, due: due ? iso(due) : '' });
const store = {
  tasks: [task('Rückruf Herr Müller', inDays(0)), task('Belege für die Steuer sortieren', inDays(0)), task('Milch und Äpfel kaufen'), task('Geschenk für Oma', inDays(4)), task('Fahrrad zur Werkstatt')],
  events: [{ date: inDays(0), time: '14:30', text: 'Zahnarzt Dr. Weber, Bahnhofstraße 12' }, { date: inDays(0), time: '18:00', text: 'Training' }, { date: inDays(2), time: '09:00', text: 'Werkstatt, Winterreifen' }, { date: inDays(5), time: '19:30', text: 'Essen mit Anton' }],
  kinds: [{ name: 'Auto', what: 'Cerebro entscheidet selbst: Aufgabe, Termin oder Notiz.' }, { name: 'Einkaufsliste', what: 'Jeden Artikel als eigene Zeile.' }, { name: 'Trainingslog', what: 'Übung, Gewicht und Wiederholungen als Tabelle.' }, { name: 'Tagebuch', what: 'Fließtext, nur Füllwörter weg.' }],
  recordings: [
    { when: inDays(0), at: '07:52', len: 14, kind: 'Auto', text: 'Ich muss heute noch Herrn Müller zurückrufen, es geht um das Angebot.', out: 'Aufgabe: Rückruf Herr Müller', marks: [] },
    { when: inDays(-2), at: '18:20', len: 47, kind: 'Gesprächsnotiz', text: 'Frau Keller aus dem zweiten Stock hat jetzt den Zweitschlüssel. Sie ist vormittags da. Falls sie im Urlaub ist, liegt er bei ihrer Tochter.', out: 'Notiz: Zweitschlüssel bei Frau Keller', marks: [0.08, 0.62] },
    { when: inDays(-3), at: '21:05', len: 31, kind: 'Tagebuch', text: 'Das Hochbeet steht endlich. Die Bretter von links haben gereicht, die Folie nicht. Nächstes Mal zwei Rollen kaufen.', out: 'Tagebuch', marks: [0.7] },
    { when: inDays(-6), at: '09:05', len: 9, kind: 'Auto', text: 'Den Zweitschlüssel nächste Woche bei Frau Keller nachmachen lassen.', out: 'Aufgabe: Zweitschlüssel nachmachen (nächste Woche)', marks: [] },
  ],
  standard: 0, pending: 0, battery: 76, web: false, setup: false, rotate: 0, slider: 1, voice: 0, english: 0, keepDays: 7,
};

// ---------- Oberfläche der Firmware laden
const { instance } = await WebAssembly.instantiate(Uint8Array.from(atob(OBERFLAECHE), c => c.charCodeAt(0)), {});
const fw = instance.exports, enc = new TextEncoder();
const send = s => { const b = enc.encode(s), p = fw.puffer(b.length); new Uint8Array(fw.memory.buffer, p, b.length).set(b); };
const clean = s => String(s).replace(/[\t\n\r]/g, ' ');
const dueEvent = () => store.events.filter(e => iso(e.date) >= iso(now())).sort((a, b) => (iso(a.date) + a.time).localeCompare(iso(b.date) + b.time))[0];
const briefing = () => {
  const ev = store.events.filter(e => iso(e.date) === iso(now())).length, due = store.tasks.filter(t => t.due && t.due <= iso(now())).length;
  const n = (k, one, many) => k === 1 ? one : `${['Keine', '', 'Zwei', 'Drei', 'Vier', 'Fünf', 'Sechs'][k] ?? k} ${many}`;
  return store.english ? `${ev} events today. ${due} tasks are due. Bring the documents for Dr. Weber.` : `${n(ev, 'Ein Termin', 'Termine')} heute. ${n(due, 'Eine Aufgabe', 'Aufgaben')} fällig. Für Dr. Weber die Überweisung mitnehmen.`;
};
const pushData = () => {
  const e = dueEvent(), L = [`h\t${store.battery}\t1\t${store.pending}\t${clock()}`, `d\t${iso(now())}`];
  if (e) L.push(`n\tT\t${iso(e.date)}\t${e.time}\t${clean(e.text)}`);
  L.push(`b\t${briefing()}`, ...store.kinds.map(k => `p\t${clean(k.name)}`), `s\t${store.standard}`, ...store.tasks.map(t => `t\t${clean(t.text)}\t${t.due}`));
  L.push(`e\t${store.rotate}\t${store.slider}\t${store.voice}\t${store.english}`, `i\t1.0.0\t27\t192.168.178.42\t${store.english ? 'paired' : 'gekoppelt'}`);
  if (store.web) L.push('w\tcerebro.local\t192.168.178.42\t042917');
  if (store.setup) L.push('u\tCerebro-0D25\txbwhfcxk72');
  send(L.join('\n')); fw.daten();
};
const grab = p => new Uint8Array(fw.memory.buffer, p, 4736).slice();
const sheet = z => { send([z.style ?? 0, ...(z.hints ?? ['', '', '']), z.title, z.mid?.[0] ?? '', z.mid?.[1] ?? '', z.low?.[0] ?? '', z.low?.[1] ?? '', z.big ? 1 : 0].join('\t')); return grab(fw.zettel()); };

const PAPER = [233, 235, 232], INK = [20, 22, 23];
const toImage = (bits, mix) => {
  const im = new ImageData(128, 296);
  for (let i = 0; i < 128 * 296; i++) {
    const black = bits[i >> 3] >> (7 - (i & 7)) & 1, v = mix ? mix(black, i) : black;
    for (let k = 0; k < 3; k++) im.data[i * 4 + k] = PAPER[k] + (INK[k] - PAPER[k]) * v;
    im.data[i * 4 + 3] = 255;
  }
  return im;
};
const drawFlat = (id, bits) => $(id).getContext('2d').putImageData(toImage(bits), 0, 0);

// E-Paper: Teilauffrischung mit kurzem Geisterbild, nach fünf davon einmal voll mit Umkehrblitz.
const createPanel = target => {
  const small = document.createElement('canvas'); small.width = 128; small.height = 296; const sx = small.getContext('2d');
  let shown = null, run = 0, partial = 5;
  const put = im => { sx.putImageData(im, 0, 0); target.screen.ctx.drawImage(small, 0, 0, 512, 1184); target.refresh(); };
  return async bits => {
    if (shown && bits.every((b, i) => b === shown[i])) return;
    const old = shown, mine = ++run; shown = bits;
    if (reduced || !old) { put(toImage(bits)); return; }
    const was = i => old[i >> 3] >> (7 - (i & 7)) & 1;
    const steps = partial++ >= 5 ? [[(b, i) => 1 - was(i), 110], [() => 1, 110], [() => 0, 110], [b => 1 - b, 110], [b => b, 0]]
      : [[(b, i) => was(i) * .55 + b * .3, 90], [(b, i) => b * .85 + was(i) * .15, 110], [(b, i) => Math.min(1, b + was(i) * .035), 0]];
    if (partial > 6) partial = 0;
    for (const [f, ms] of steps) { if (mine !== run) return; put(toImage(bits, f)); if (ms) await wait(ms); }
  };
};

// ---------- 3D
let D3 = null, device = null, explosion = null, dock = null;
try {
  D3 = await createScenes(reduced);
} catch (e) { console.error(e); }
const layoutKeys = p => {
  const st = $('stage'), H = st.clientHeight, W = st.clientWidth, small = W < 560;
  let y = small ? 26 : 60;
  for (const k of ['up', 'down', 'rec']) {
    const b = $('k-' + k), h = b.offsetHeight, top = Math.min(Math.max(y, p[k][1] - h / 2), H - h * (k === 'rec' ? 1 : 2) - 14);
    b.style.top = top + 'px'; y = top + h + 12;
    const x2 = W - b.offsetWidth, y2 = top + h / 2, [x1, y1] = p[k], mid = x2 - 14;
    $('l-' + k).setAttribute('d', p.visible && x1 < mid ? `M${x1} ${y1}H${Math.max(x1, mid - Math.abs(y2 - y1))}L${mid} ${y2}H${x2}` : '');
    $('c-' + k).style.display = p.visible && x1 < mid ? '' : 'none'; $('c-' + k).setAttribute('cx', x1); $('c-' + k).setAttribute('cy', y1);
    recAt[0] = k === 'rec' ? x1 : recAt[0]; recAt[1] = k === 'rec' ? y1 : recAt[1];
  }
};
const recAt = [200, 300];
if (D3) device = D3.live($('geraet'), { onKey: (k, on) => { stopShow(); key(k, on); }, onLayout: layoutKeys });
else { $('geraet').remove(); layoutKeys({ visible: false, up: [0, 90], down: [0, 160], rec: [0, 260] }); }
const panel = device ? createPanel(device) : async () => {};

// ---------- Rückmeldung: Lage unter dem Gerät, LED, Vibration, Flut
const say = (title, text = '') => {
  $('lage').innerHTML = `<span class="mask"><span><b>${esc(title)}</b><p>${text}</p></span></span>`;
  if (!reduced) gsap.from('#lage .mask>span', { yPercent: 100, duration: .45, ease: 'power3.out' });
};
const buzz = p => { try { navigator.vibrate?.(p); } catch {} };
let ledOn = false, blinker = 0;
const led = on => { device?.led(on); ledOn = on; };
const blink = on => { clearInterval(blinker); if (on) { let v = false; blinker = setInterval(() => led(v = !v), 500); } else led(false); };
const flood = on => {
  const s = $('stage').getBoundingClientRect(), t = $('flut').getBoundingClientRect(), x = s.left - t.left + recAt[0], y = s.top - t.top + recAt[1], r = Math.hypot(Math.max(x, t.width - x), Math.max(y, t.height - y)) + 20;
  gsap.killTweensOf('#flut');
  gsap.fromTo('#flut', on ? { clipPath: `circle(0px at ${x}px ${y}px)` } : { clipPath: `circle(${r}px at ${x}px ${y}px)` }, { clipPath: `circle(${on ? r : 0}px at ${x}px ${y}px)`, duration: reduced ? 0 : on ? .8 : .55, ease: on ? 'power2.inOut' : 'power3.inOut' });
};

// ---------- Tastenbeschriftung nach Bildschirm
let overlay = null, recStart = 0;
const screenCode = () => { const c = fw.bildschirm(); return [c >> 10, c & 1023]; };
const LABELS = {
  start: [['Briefing', 'doppelt: Woche'], ['Menü', 'halten: Status'], ['Aufnahme', 'halten: Frage']],
  menu: [['Hoch', 'blättern'], ['Runter', 'blättern'], ['Aufnehmen', 'halten: als Standard']],
  menuFix: [['Hoch', 'blättern'], ['Runter', 'blättern'], ['Öffnen', '']],
  rec: [['Marker', 'Stelle merken'], ['Pause', ''], ['Speichern', '']],
  pause: [['Marker', 'in der Pause aus'], ['Fortsetzen', ''], ['Speichern', '']],
  tasks: [['Hoch', 'wählen'], ['Runter', 'wählen'], ['Zurück', 'halten: abhaken']],
  settings: [['Hoch', 'wählen'], ['Runter', 'wählen'], ['Umschalten', '']],
  message: [['Zum Start', ''], ['Zum Start', ''], ['Zum Start', '']],
  ask: [['', ''], ['', ''], ['Loslassen', 'sendet die Frage']], close: [['Schließen', ''], ['Schließen', ''], ['Schließen', '']],
};
const labels = () => {
  const [s, low] = screenCode();
  let l = LABELS.start;
  if (overlay) l = overlay === 'ask' ? LABELS.ask : LABELS.close;
  else if (s === 1) l = low < store.kinds.length ? LABELS.menu : LABELS.menuFix;
  else if (s === 2) l = low & 512 ? LABELS.pause : LABELS.rec;
  else if (s === 3) l = LABELS.message; else if (s === 6) l = LABELS.close;
  else if (s === 4) l = LABELS.tasks; else if (s === 5) l = LABELS.settings;
  ['up', 'down', 'rec'].forEach((k, i) => { $('k-' + k).children[0].textContent = l[i][0] || ['HOCH', 'RUNTER', 'REC'][i]; $('k-' + k).children[1].textContent = l[i][1] || (l[i][0] ? ['HOCH', 'RUNTER', 'REC'][i] : ''); });
};
const draw = () => { pushData(); if (!overlay) panel(grab(fw.bild())); labels(); };
const showOverlay = (name, z) => { overlay = name; pushData(); panel(sheet(z)); labels(); };
const closeOverlay = () => { overlay = null; draw(); };

// ---------- Aufnahmen und ihre Auswertung
const thu = nextWeekday(4);
const SAMPLES = [
  { say: 'Zahnarzt am Donnerstag um halb drei.', kind: 'Termin', text: 'Zahnarzt', facts: [['Wann', `${dayName(thu)}, ${dayShort(thu)}, 14:30`], ['Landet in', 'Terminen und auf dem Startbildschirm']], apply: () => store.events.push({ date: thu, time: '14:30', text: 'Zahnarzt' }) },
  { say: 'Ich muss bis morgen noch das Paket zurückschicken.', kind: 'Aufgabe', text: 'Paket zurückschicken', facts: [['Fällig', `morgen, ${dayShort(inDays(1))}`], ['Landet in', 'Aufgaben']], apply: () => store.tasks.unshift(task('Paket zurückschicken', inDays(1))) },
  { say: 'Irgendwann nächsten Monat die Heizung entlüften.', kind: 'Aufgabe', text: 'Heizung entlüften (irgendwann nächsten Monat)', facts: [['Fällig', 'offen, Cerebro rät kein Datum'], ['Landet in', 'Aufgaben, mit deinen Worten dahinter']], apply: () => store.tasks.unshift(task('Heizung entlüften (nächsten Monat)')) },
  { say: 'Milch, Äpfel und Batterien, die kleinen.', kind: 'Einkaufsliste', text: 'Milch / Äpfel / Batterien AAA', facts: [['Aufnahmeart', 'Einkaufsliste, vorher im Menü gewählt'], ['Landet in', 'Aufgaben, je Artikel eine Zeile']], apply: () => store.tasks.unshift(task('Milch'), task('Äpfel'), task('Batterien AAA')) },
  { say: 'Idee: Lochblech an die Wand, dann passt das Dock drunter.', kind: 'Notiz', text: 'Lochblech an die Wand, Dock darunter', facts: [['Fällig', 'nichts zu tun'], ['Landet in', 'Aufnahmen, über die Suche und per Frage zu finden']], apply: () => {} },
];
let sampleAt = 1;
const finishRecording = async () => {
  const s = store.kinds[recKind]?.name === 'Einkaufsliste' ? SAMPLES[3] : SAMPLES[sampleAt % 3]; if (s !== SAMPLES[3]) sampleAt++;
  await wait(2300);
  if (!store.pending) return;
  store.pending = Math.max(0, store.pending - 1);
  s.apply(); store.recordings.unshift({ when: now(), at: clock(), len: Math.max(3, Math.round((performance.now() - recStart) / 1000)), kind: store.kinds[recKind]?.name ?? 'Auto', text: s.say, out: `${s.kind}: ${s.text.replaceAll(' / ', ', ')}`, marks: [] });
  changed();
  say(`${s.kind}: ${s.text.replaceAll(' / ', ', ')}`, `Gesagt: „${esc(s.say)}“ Der Eintrag steht jetzt auf dem Gerät und <a href="#browser">in der Web-Ansicht</a>.`);
};
let recKind = 0;
const ACT = {
  1: i => { recKind = i; recStart = performance.now(); buzz(80); setTimeout(() => { fw.ereignis(1, i, demoTime().getHours(), demoTime().getMinutes(), performance.now()); led(true); flood(true); draw(); say('Aufnahme läuft.', 'Die LED bleibt an, das WLAN geht aus. HOCH setzt einen Marker, RUNTER macht Pause, REC speichert.'); }, 230); },
  2: () => { fw.ereignis(2, 0, 0, 0, performance.now()); led(false); flood(false); buzz([60, 60, 60]); store.pending++; draw(); say('Gesichert.', 'Die Aufnahme liegt auf der microSD-Karte und geht jetzt zur Auswertung.'); finishRecording(); },
  3: () => say('Marker gesetzt.', 'Kein Ton, keine Vibration, das wäre im Mikrofon zu hören. Das Display zählt mit.'),
  4: i => completeTask(store.tasks[i]?.id, true),
  5: () => { const p = screenCode()[1] & 512; say(p ? 'Pause.' : 'Es geht weiter.', p ? 'Die Pause steht in den Metadaten, im Ton fehlt sie.' : 'Dieselbe Aufnahme läuft weiter.'); },
  6: i => { store.standard = i; changed(); say(`${store.kinds[i].name} ist jetzt der Standard.`, 'REC startet ab jetzt sofort mit dieser Art.'); },
  7: w => { showOverlay('close', w ? weekSheet() : daySheet()); say(w ? 'Wochenbriefing.' : 'Tagesbriefing.', w ? 'Was war, was offen ist und worüber du geredet hast.' : 'HOCH doppelt gedrückt zeigt die Woche.'); },
  8: () => { showOverlay('close', { title: 'Status', mid: ['AKKU', `${store.battery} %|reicht rund 6 Tage`], big: 1, low: ['WLAN', `Zuhause|${store.pending} Aufnahmen warten|27 GB frei`] }); say('Status.', 'Mit eingeschalteten Ansagen spricht das Gerät ihn auch.'); },
  10: () => { store.pending = 0; buzz(20); draw(); say('Synchronisiert.', 'Wartende Aufnahmen gehen sofort raus. Sonst passiert das nach jeder Aufnahme von selbst.'); },
  11: () => { say('WLAN einrichten.', 'Das Gerät öffnet ein eigenes WLAN. Im Handy verbinden, Heimnetz und Schlüssel eintragen. Es merkt sich bis zu fünf Netze.'); setTimeout(() => { store.setup = true; draw(); }, 900); },
  12: () => { say('Web-Ansicht läuft.', 'Adresse und PIN stehen auf dem Display. <a href="#browser">Zur Web-Ansicht</a>'); setTimeout(() => { store.web = true; draw(); }, 900); },
  13: () => { store.rotate ^= 1; draw(); say('Anzeige gedreht.', 'Um 180 Grad.'); }, 14: () => { store.slider ^= 1; draw(); },
  15: () => { store.voice ^= 1; draw(); say(store.voice ? 'Ansagen an.' : 'Ansagen aus.', 'Damit bedienst du das Menü, ohne hinzusehen.'); },
  16: () => { store.english ^= 1; draw(); say(store.english ? 'English.' : 'Deutsch.', 'Menü, Datum und Transkription folgen der Sprache.'); },
};
const completeTask = (id, onDevice) => {
  const t = store.tasks.find(x => x.id === id); if (!t) return;
  store.tasks = store.tasks.filter(x => x.id !== id); buzz(20); changed();
  if (onDevice) say('Abgehakt.', `„${esc(t.text)}“ ist überall weg: auf dem Gerät, im Browser und am Handy.`);
};

// ---------- Frage und Antwort
const daySheet = () => {
  const ev = store.events.filter(e => iso(e.date) === iso(now())), due = store.tasks.filter(t => t.due && t.due <= iso(now()));
  return { title: 'Heute', hints: ['zurück', 'zurück', 'zurück'], mid: [`${ev.length} TERMINE`, ev.map(e => `${e.time} ${e.text.split(/[, ]/)[0]}`).join('|') || 'Nichts geplant'], big: 1, low: [`${due.length} FÄLLIG`, due.map(t => t.text).join('|') + '||Überweisung mitnehmen'] };
};
const weekSheet = () => ({ title: 'Woche', hints: ['zurück', 'zurück', 'zurück'], mid: ['ZAHLEN', `23 Aufnahmen|9 erledigt|${store.tasks.length} offen|4 Termine`], big: 1, low: ['THEMEN', 'Hochbeet, Angebot|Müller, Geschenk|für Oma||Offen seit Montag:|Fahrrad'] });
const answerSheet = () => ({ title: 'Antwort', hints: ['zurück', 'zurück', 'zurück'], mid: ['', 'Den Schlüssel hat Frau Keller, 2. Stock. Vormittags da.'], big: 1, low: ['QUELLEN', `${dayShort(inDays(-2))} 18:20|Gesprächsnotiz||${dayShort(inDays(-6))} 09:05|Auto`] });
let asking = 0;
const ask = {
  start() { asking = performance.now(); led(true); flood(true); showOverlay('ask', { style: 1, title: 'FRAGE', hints: ['', '', 'loslassen'], mid: ['HÖRT ZU', 'Sprich, solange du die Taste hältst.'] }); say('Cerebro hört zu.', 'Beispielfrage: „Wer hat den Zweitschlüssel?“ Loslassen sendet sie.'); },
  async send() {
    const mine = asking; flood(false); led(false); buzz(60); blink(true);
    showOverlay('search', { style: 2, title: 'SUCHE', mid: ['FRAGE', 'Wer hat den Zweitschlüssel?'], big: 1 }); say('Frage gesendet.', 'Die LED blinkt, bis die Antwort da ist. Mitgeschickt werden nur passende Texte, nicht das ganze Archiv.');
    await wait(2600); if (mine !== asking || overlay !== 'search') return blink(false);
    blink(false); showOverlay('close', answerSheet()); say('Antwort mit Quellen.', 'Unten stehen die beiden Aufnahmen, aus denen sie stammt.');
  },
};

// ---------- Tasten: Rohpegel wie an den Pins, die Firmware erkennt kurz, lang und doppelt
const bits = { up: 0, down: 0, rec: 0 }; let poll = 0, idleAt = 0;
const tick = () => {
  const t = performance.now(), n = fw.tasten(bits.up | bits.down << 1 | bits.rec << 2, t);
  const got = Array.from({ length: n }, (_, i) => fw.geste(i));
  for (const g of got) gesture(g >> 2, g & 3);
  if (bits.up || bits.down || bits.rec) idleAt = t + 700;
  if (t > idleAt) { clearInterval(poll); poll = 0; }
};
const gesture = (b, press) => {
  if (press === 3) { if (b === 2 && overlay === 'ask') ask.send(); return; }
  if (overlay) { if (overlay !== 'ask') { blink(false); asking = 0; buzz(20); closeOverlay(); say('Startbildschirm.', 'Datum, nächster Termin, Kurzfassung des Tages.'); } return; }
  const [s] = screenCode();
  if (s === 0 && b === 2 && press === 1) return ask.start();
  pushData();
  if (s === 3) { store.web = store.setup = false; }
  const r = fw.druck(b, press, performance.now()), a = r >> 8;
  if (s !== 2 && a !== 1) buzz(20);
  draw(); ACT[a]?.(r & 255);
  if (!a) explain(s);
};
const explain = was => {
  const [s, low] = screenCode();
  if (s === was && s !== 1) return;
  if (s === 1) low < store.kinds.length ? say(`Menü: ${store.kinds[low].name}`, esc(store.kinds[low].what) || 'Eigene Aufnahmeart.') : say('Menü.', 'Nach den Aufnahmearten kommen Aufgaben, WLAN, Web-Ansicht und Einstellungen.');
  if (s === 4) say('Aufgaben.', 'REC halten hakt die gewählte Aufgabe ab.');
  if (s === 5) say('Einstellungen.', 'Drehung, Einschalter, Ansagen und Sprache.');
  if (s === 0) say('Startbildschirm.', 'Datum, nächster Termin, Kurzfassung des Tages.');
};
const key = (k, on) => { bits[k] = on ? 1 : 0; $('k-' + k).classList.toggle('down', on); device?.press(k, on); idleAt = performance.now() + 700; if (!poll) poll = setInterval(tick, 16); tick(); };
for (const k of ['up', 'down', 'rec']) {
  const b = $('k-' + k); let held = false;
  const down = e => { if (held) return; held = true; stopShow(); key(k, true); if (e.pointerId !== undefined) b.setPointerCapture(e.pointerId); };
  const up = () => { if (held) { held = false; key(k, false); } };
  b.addEventListener('pointerdown', e => { if (e.button === 0) down(e); }); b.addEventListener('pointerup', up); b.addEventListener('pointercancel', up); b.addEventListener('lostpointercapture', up); b.addEventListener('blur', up);
  b.addEventListener('contextmenu', e => e.preventDefault());
  b.addEventListener('keydown', e => { if ((e.key === ' ' || e.key === 'Enter') && !e.repeat) { e.preventDefault(); down({}); } }); b.addEventListener('keyup', e => { if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); up(); } });
}
setInterval(() => { const a = fw.bildschirm(); pushData(); fw.ereignis(0, 0, 0, 0, performance.now()); if (fw.bildschirm() !== a) { store.web = store.setup = false; draw(); } }, 1000);

// ---------- Vorführungen: spielen echte Tastendrücke ab
let show = 0;
const stopShow = () => { if (show) { show = 0; for (const k in bits) if (bits[k]) key(k, false); document.querySelectorAll('#shows .btn').forEach(b => b.setAttribute('aria-pressed', false)); } };
const tap = (k, ms = 130) => ['tap', k, ms];
const find = name => () => store.kinds.findIndex(k => k.name === name);
const SHOWS = [
  ['Gedanke aufnehmen', [tap('rec'), 2800, tap('rec')]],
  ['Marker und Pause', [tap('rec'), 1900, tap('up'), 1300, tap('up'), 1500, tap('down'), 2000, tap('down'), 1500, tap('rec')]],
  ['Frage stellen', [tap('rec', 3000)]],
  ['Tag und Woche', [tap('up'), 4200, tap('down'), 1100, tap('up', 90), 110, tap('up', 90)]],
  ['Einkaufsliste', [tap('down'), 1100, ['to', find('Einkaufsliste')], 900, tap('rec'), 2800, tap('rec')]],
  ['Aufgabe abhaken', [tap('down'), 900, ['to', () => store.kinds.length], 800, tap('rec'), 1700, tap('down'), 1100, tap('rec', 850)]],
  ['Web-Ansicht starten', [tap('down'), 900, ['to', () => store.kinds.length + 3], 700, tap('rec')]],
];
const runShow = async (i, btn) => {
  stopShow(); const mine = show = Date.now() + i;
  btn.setAttribute('aria-pressed', true); device?.turn();
  if (innerWidth < 900) $('stage').scrollIntoView({ behavior: reduced ? 'auto' : 'smooth', block: 'center' });
  if (screenCode()[0] === 2) { led(false); flood(false); }
  blink(false); asking = 0; overlay = null; store.web = store.setup = false; fw.neu(); draw(); await wait(700);
  const press = async (k, ms) => { if (show !== mine) return; key(k, true); await wait(ms); if (show === mine) { key(k, false); } };
  for (const st of SHOWS[i][1]) {
    if (show !== mine) return;
    if (typeof st === 'number') await wait(st);
    else if (st[0] === 'tap') await press(st[1], st[2]);
    else { let g = 0; while (show === mine && screenCode()[0] === 1 && screenCode()[1] !== st[1]() && g++ < 20) { await press('down', 90); await wait(300); } }
  }
  if (show === mine) { show = 0; btn.setAttribute('aria-pressed', false); }
};
$('shows').innerHTML = SHOWS.map((s, i) => `<button class="btn" type="button" aria-pressed="false" data-i="${i}">${s[0]}</button>`).join('');
$('shows').addEventListener('click', e => { const b = e.target.closest('button'); if (b) runShow(+b.dataset.i, b); });
$('geraet')?.addEventListener('keydown', e => { const d = { ArrowLeft: -.35, ArrowRight: .35 }[e.key]; if (d && device) { e.preventDefault(); turned += d; device.turn(-.5 + turned); } }); let turned = 0;

// ---------- Aus einem Satz wird ein Eintrag
let said = 0;
$('says').innerHTML = SAMPLES.map((s, i) => `<button type="button" role="radio" aria-checked="${i === 0}" data-i="${i}" tabindex="${i ? -1 : 0}">„${esc(s.say)}“</button>`).join('');
const ticket = i => {
  said = i; const s = SAMPLES[i];
  [...$('says').children].forEach((b, k) => { b.setAttribute('aria-checked', k === i); b.tabIndex = k === i ? 0 : -1; });
  const bars = Array.from({ length: 34 }, (_, k) => 10 + Math.abs(Math.sin(k * 1.7 + i * 2.1) * Math.sin(k * .33 + i)) * 88);
  $('ticket').innerHTML = `<div><div class="wave" aria-hidden="true">${bars.map(h => `<i style="height:${h.toFixed(0)}%"></i>`).join('')}</div></div><div><span class="tag">${esc(s.kind)}</span><span class="mask"><span><p class="px res">${s.text.split(' / ').map(esc).join('<br>')}</p></span></span><dl class="facts">${s.facts.map(f => `<dt>${f[0]}</dt><dd>${esc(f[1])}</dd>`).join('')}</dl></div>`;
  if (!reduced) { gsap.from('#ticket .wave i', { scaleY: .06, duration: .5, stagger: .012, ease: 'power2.out' }); gsap.from('#ticket .mask>span', { yPercent: 105, duration: .55, delay: .3, ease: 'power3.out' }); }
};
$('says').addEventListener('click', e => { const b = e.target.closest('button'); if (b) ticket(+b.dataset.i); });
$('says').addEventListener('keydown', e => { const d = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key]; if (d) { e.preventDefault(); ticket((said + d + SAMPLES.length) % SAMPLES.length); $('says').children[said].focus(); } });

// ---------- Aufnahmearten
const PRESETS = [['Messwerte', 'Trage jeden Wert mit Einheit und Uhrzeit in eine Tabelle ein.'], ['Zitat', 'Wortlaut, wer es gesagt hat, wo.'], ['Projektidee', 'Fasse die Idee in einem Satz zusammen und nenne den nächsten Schritt.'], ['Traumtagebuch', 'Fließtext in der Gegenwart, Datum als Überschrift.']];
$('vorlagen').innerHTML = '<span>Vorlagen:</span>' + PRESETS.map((p, i) => `<button type="button" class="btn" data-i="${i}">${p[0]}</button>`).join('');
$('vorlagen').addEventListener('click', e => { const b = e.target.closest('button'); if (b) { [$('art-name').value, $('art-text').value] = PRESETS[b.dataset.i]; } });
let fresh = 1;
$('neu').addEventListener('submit', e => {
  e.preventDefault(); const name = clean($('art-name').value).trim(); if (!name) return;
  const at = store.kinds.findIndex(k => k.name.toLowerCase() === name.toLowerCase()), k = { name, what: clean($('art-text').value).trim() };
  if (at >= 0) { store.kinds[at] = k; fresh = at; } else { store.kinds.push(k); fresh = store.kinds.length - 1; }
  e.target.reset(); changed();
});
$('artliste').addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b) return; const i = +b.dataset.i;
  store.kinds.splice(i, 1); if (store.standard === i) store.standard = 0; else if (store.standard > i) store.standard--; fresh = Math.min(fresh, store.kinds.length - 1); changed();
});
const renderKinds = () => { $('artliste').innerHTML = store.kinds.map((k, i) => `<li><span><b>${esc(k.name)}</b>${i === store.standard ? ' <span class="tag">Standard</span>' : ''}</span>${i ? `<button type="button" data-i="${i}" aria-label="${esc(k.name)} entfernen">entfernen</button>` : ''}</li>`).join(''); };

// ---------- Web-Ansicht
const TABS = ['Aufgaben', 'Termine', 'Aufnahmen']; let tab = 0, open_ = -1, query = '', playing = 0;
$('tabs').innerHTML = TABS.map((t, i) => `<button role="tab" type="button" data-i="${i}">${t}</button>`).join('');
const dueText = t => !t.due ? '' : t.due === iso(now()) ? 'heute' : t.due === iso(inDays(1)) ? 'morgen' : `bis ${t.due.slice(8)}.${t.due.slice(5, 7)}.`;
const taskList = () => store.tasks.length ? `<ul class="liste">${store.tasks.map(t => `<li><button class="haken" type="button" data-task="${t.id}" aria-label="${esc(t.text)} abhaken"></button><span>${esc(t.text)}</span><span class="wann">${dueText(t)}</span></li>`).join('')}</ul>` : '<p>Keine offenen Aufgaben.</p>';
const hl = s => { if (!query) return esc(s); const i = s.toLowerCase().indexOf(query.toLowerCase()); return i < 0 ? esc(s) : esc(s.slice(0, i)) + '<mark>' + esc(s.slice(i, i + query.length)) + '</mark>' + esc(s.slice(i + query.length)); };
const whenText = d => iso(d) === iso(now()) ? 'heute' : iso(d) === iso(inDays(-1)) ? 'gestern' : dayShort(d);
const recRows = () => { const l = store.recordings.map((r, i) => [r, i]).filter(([r]) => !query || (r.text + r.kind + r.out).toLowerCase().includes(query.toLowerCase())); return l.length ? `<ul class="liste">${l.map(([r, i]) => `<li><button type="button" class="aufnahme" data-rec="${i}"><small>${whenText(r.when)}, ${r.at}, ${r.len} s, ${esc(r.kind)}</small><span>${hl(r.text)}</span></button></li>`).join('')}</ul>` : '<p style="margin-top:14px">Nichts gefunden. Such nach einem Wort, das du gesagt hast.</p>'; };
const renderWeb = () => {
  [...$('tabs').children].forEach((b, i) => { b.setAttribute('aria-selected', i === tab); b.tabIndex = i === tab ? 0 : -1; });
  const box = $('inhalt');
  if (tab === 0) box.innerHTML = taskList();
  else if (tab === 1) box.innerHTML = `<ul class="liste">${[...store.events].sort((a, b) => (iso(a.date) + a.time).localeCompare(iso(b.date) + b.time)).map(e => `<li><span class="px blatt">${e.date.getDate()}</span><span><b>${esc(e.text)}</b><br>${dayName(e.date)}, ${e.time}</span></li>`).join('')}</ul>`;
  else if (open_ < 0) { box.innerHTML = `<label for="suche">Suche in allem, was du gesagt hast<input id="suche" type="search" value="${esc(query)}" placeholder="zum Beispiel Schlüssel"></label><div id="treffer">${recRows()}</div>`; $('suche').addEventListener('input', e => { query = e.target.value.trim(); $('treffer').innerHTML = recRows(); }); }
  else {
    const r = store.recordings[open_], words = r.text.split(' ');
    box.innerHTML = `<button type="button" class="btn" data-back>Alle Aufnahmen</button><p style="margin-top:16px"><b>${dayName(r.when)}, ${dayShort(r.when)}, ${r.at}</b><br>${esc(r.kind)}, ${r.len} Sekunden</p><div class="player" aria-hidden="${!r.marks.length}">${Array.from({ length: 60 }, (_, k) => `<i style="height:${(12 + Math.abs(Math.sin(k * 1.9 + r.len) * Math.sin(k * .27 + r.len)) * 86).toFixed(0)}%"></i>`).join('')}${r.marks.map((m, k) => `<button type="button" data-mark="${m}" style="left:${m * 100}%" aria-label="Zu Marker ${k + 1} springen"></button>`).join('')}</div><div class="reihe"><button type="button" class="btn" data-play>Anhören</button></div><p>${words.map(w => `<span class="wort">${esc(w)}</span>`).join(' ')}</p><p style="margin-top:14px"><span class="tag">Daraus wurde</span> ${esc(r.out)}</p>`;
  }
};
const stopPlay = () => { playing = 0; try { speechSynthesis.cancel(); } catch {} const b = document.querySelector('[data-play]'); if (b) b.textContent = 'Anhören'; };
const play = async (from = 0) => {
  stopPlay(); const mine = playing = Date.now(), r = store.recordings[open_], bars = [...document.querySelectorAll('.player i')], words = [...document.querySelectorAll('.wort')];
  const first = Math.round(from * words.length), ms = Math.max(2500, r.text.length * 68);
  try { const u = new SpeechSynthesisUtterance(words.slice(first).map(w => w.textContent).join(' ')); u.lang = 'de-DE'; speechSynthesis.speak(u); } catch {}
  document.querySelector('[data-play]').textContent = 'Stopp';
  const t0 = performance.now();
  const step = () => {
    if (playing !== mine) return words.forEach(w => w.classList.remove('an'));
    const p = from + (performance.now() - t0) / ms;
    bars.forEach((b, i) => b.classList.toggle('an', i / bars.length <= p)); words.forEach((w, i) => w.classList.toggle('an', i === Math.floor(p * words.length)));
    if (p < 1) requestAnimationFrame(step); else { stopPlay(); words.forEach(w => w.classList.remove('an')); }
  };
  step();
};
$('tabs').addEventListener('click', e => { const b = e.target.closest('button'); if (b) { stopPlay(); tab = +b.dataset.i; open_ = -1; renderWeb(); } });
$('tabs').addEventListener('keydown', e => { const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (d) { tab = (tab + d + 3) % 3; open_ = -1; renderWeb(); $('tabs').children[tab].focus(); } });
$('browser').addEventListener('click', e => {
  const b = e.target.closest('button'); if (!b) return; const d = b.dataset;
  if (d.task) completeTask(+d.task);
  if (d.rec) { open_ = +d.rec; renderWeb(); }
  if ('back' in d) { stopPlay(); open_ = -1; renderWeb(); }
  if ('play' in d) playing ? stopPlay() : play();
  if (d.mark) play(+d.mark);
  if (d.keep) { store.keepDays = Math.min(60, Math.max(1, store.keepDays + +d.keep)); $('keep').textContent = store.keepDays === 1 ? '1 Tag' : store.keepDays + ' Tagen'; }
});
const renderApp = () => {
  const e = dueEvent();
  $('app').innerHTML = `${e ? `<div class="meldung"><small>Cerebro, Erinnerung</small>${esc(e.text.split(',')[0])}, ${iso(e.date) === iso(now()) ? 'heute' : dayName(e.date)} um ${e.time}</div>` : ''}<h3>Heute</h3>${store.tasks.length ? `<ul class="liste">${store.tasks.slice(0, 4).map(t => `<li><button class="haken" type="button" data-task="${t.id}" aria-label="${esc(t.text)} abhaken"></button><span>${esc(t.text)}</span></li>`).join('')}</ul>` : '<p>Alles erledigt.</p>'}<div class="fuss">Für Android und iOS. Einmal per PIN gekoppelt, danach auch offline da. Ton löschen nach<div class="schritt"><button type="button" data-keep="-1" aria-label="Weniger Tage">−</button><output id="keep">${store.keepDays === 1 ? '1 Tag' : store.keepDays + ' Tagen'}</output><button type="button" data-keep="1" aria-label="Mehr Tage">+</button></div></div>`;
};

// ---------- Listen: Funktionen und Technik
const GROUPS = [
  ['Aufnehmen', [['Ohne Zeitlimit', 'Es läuft, bis die microSD-Karte voll ist. Ohne WLAN genauso.'], ['Marker', 'Wichtige Stellen beim Sprechen merken, bis zu 256 je Aufnahme.'], ['Pause', 'Eine Aufnahme, auch mit Unterbrechung.'], ['Aus dem Ruhezustand', 'REC halten, bis es vibriert. Dann läuft die Aufnahme.'], ['Stromausfall', 'Alle 5 Sekunden wird gesichert. Beim nächsten Start stellt Cerebro den Rest fertig.']]],
  ['Auswerten', [['Transkription', 'Deutsch und Englisch, automatisch erkannt.'], ['Einordnung', 'Aufgabe, Termin, Erinnerung oder Notiz.'], ['Fragen', 'Antworten aus deinen Aufnahmen, mit Quellen.'], ['Briefings', 'Tag und Woche, auf Knopfdruck oder zur festen Zeit.'], ['Abhaken per Sprache', '„Das Paket ist weg“ schließt die Aufgabe.'], ['Suche nach Bedeutung', 'Zuschaltbar. Findet „Rad reparieren“ auch, wenn du „Fahrrad zur Werkstatt“ gesagt hast.']]],
  ['Bedienen', [['Drei Tasten', 'HOCH hat einen Punkt, REC ist groß und gerillt. Du findest sie blind.'], ['Vibration', 'Jeder Druck ist zu spüren, außer während der Aufnahme.'], ['Ansagen', 'Liest das Menü vor.'], ['Zwei Sprachen', 'Deutsch und Englisch.'], ['Anzeige drehen', 'Um 180 Grad.']]],
  ['Verbinden', [['Web-Ansicht', 'Suche, Ton, Aufgaben, Kalender und Aufnahmearten. Endet nach 10 Minuten von selbst.'], ['Handy-App', 'Android und iOS, mit Erinnerungen ohne fremden Dienst.'], ['Fünf WLAN-Netze', 'Das zuletzt genutzte zuerst, dann das stärkste.'], ['Zugang entziehen', 'Ein gekoppeltes Handy lässt sich am Gerät abmelden.']]],
  ['Schützen', [['Schlüssel verschlüsselt', 'Dein OpenAI-Schlüssel liegt nicht im Klartext im Speicher.'], ['PIN', 'Sechs Ziffern vom Display. Nach fünf Fehlversuchen ist Schluss.'], ['Kosten im Blick', 'Die Einrichtungsseite zeigt, was die Auswertung im Monat kostet.'], ['Löschfrist', 'Wann der Ton verschwindet, bestimmst du.']]],
  ['Betreiben', [['Update per WLAN', 'Mit Prüfsumme. Geht etwas schief, startet die alte Fassung.'], ['Ruhezustand', 'Das Bild bleibt stehen und braucht keinen Strom.'], ['Akkuwarnung', 'Unter 15 Prozent vibriert es dreimal beim Aufwachen.'], ['Laden', 'Im Dock oder per USB-C.']]],
];
$('gruppen').innerHTML = GROUPS.map(g => `<div><h3>${g[0]}</h3><dl>${g[1].map(f => `<div><dt>${f[0]}</dt><dd>${f[1]}</dd></div>`).join('')}</dl></div>`).join('');
$('werte').innerHTML = [['Größe', '42,9 × 95,8 × 15,1 mm'], ['Anzeige', '2,9 Zoll E-Paper, 128 × 296 Pixel, Schwarz und Weiß'], ['Rechner', 'ESP32-S3'], ['Speicher', 'microSD-Karte, 115 MB je Stunde Ton'], ['Akku', '900 mAh, tauschbar'], ['Laden', 'rund 5 Stunden, Dock oder USB-C'], ['Ton', 'Mikrofon 16 kHz mono, Lautsprecher'], ['Gehäuse', 'PA12 gedruckt, mit umlaufender Dichtung'], ['Dock', '92 × 86 × 31 mm, mit Stahl beschwert'], ['Tragen', 'Öse für Kordel bis 1,5 mm, nur mit Sollbruch-Verbinder']].map(w => `<div><dt>${w[0]}</dt><dd>${w[1]}</dd></div>`).join('');

// ---------- Alles, was vom Bestand abhängt, neu zeichnen
let dockPanel = null, explodedPanel = null;
const changed = () => {
  draw(); renderKinds(); renderWeb(); renderApp();
  drawFlat('s-antwort', sheet(answerSheet())); drawFlat('s-tag', sheet(daySheet())); drawFlat('s-woche', sheet(weekSheet()));
  drawFlat('s-menue', grab(fw.bild_von(1024 + Math.min(fresh, store.kinds.length - 1), 0, 0, 0)));
  explodedPanel?.(grab(fw.bild_von(0, 0, 0, 0))); if (docked) dockPanel?.(sheet(tableSheet()));
};
let docked = true;
const tableSheet = () => { const d = now(), ev = store.events.filter(e => iso(e.date) === iso(d)); return { title: dayName(d), mid: ['ALS NÄCHSTES', ev.map(e => `${e.time} ${e.text.split(/[, ]/)[0]}`).join('|') || 'Nichts geplant'], big: 1, low: ['AUFGABEN', store.tasks.slice(0, 5).map(t => '- ' + (t.text.length > 15 ? t.text.slice(0, 14).trim() + '…' : t.text)).join('|')] }; };

// ---------- Aufbau
const PARTS = {
  scheibe: ['Scheibe', 'Polycarbonat, 0,3 mm tiefer als der Rahmen. Fällt das Gerät flach, trifft der Rahmen zuerst.'],
  frontschale: ['Frontschale', 'Gedrucktes PA12 mit Tasten, Lichtleiter für die LED und Öse für die Kordel. Hinter den Tasten dichtet Silikon.'],
  display: ['Display', 'E-Paper mit 2,9 Zoll. Die Leitung ist nach hinten gefaltet und steckt in der Hauptplatine.'],
  traeger: ['Träger', 'Hält Display und Platinen an ihrem Platz.'],
  haupt: ['Hauptplatine', 'Mit ESP32-S3, WLAN, Mikrofon, Uhr und Kartenschacht.'],
  zusatz: ['Zusatzplatine', 'Trägt Tasten, Schieber, LED, Vibration und den Ladeweg vom Dock. Eigener Entwurf in KiCad.'],
  akku: ['Akku', '900 mAh neben der Platine statt dahinter, deshalb ist Cerebro nur 15 mm dick. Daneben sitzt der Vibrationsmotor.'],
  dichtung: ['Dichtung', 'Silikonschaum in einer Nut, einmal ringsum ohne Unterbrechung.'],
  deckel: ['Rückdeckel', 'Eine Schraube unten, oben Zungen. Die 31 Löcher gehören zum Lautsprecher, dahinter liegt eine Schutzmembran.'],
};
const ORDER = ['scheibe', 'frontschale', 'display', 'traeger', 'haupt', 'zusatz', 'akku', 'dichtung', 'deckel'];
const st = $('st-aufbau'); let part = 'zusatz';
for (const id of ORDER) { const b = document.createElement('button'); b.type = 'button'; b.className = 'schild'; b.id = 'p-' + id; b.textContent = PARTS[id][0]; b.addEventListener('click', () => pickPart(id)); st.append(b); }
const pickPart = (id, move = true) => {
  part = id; for (const k of ORDER) $('p-' + k).setAttribute('aria-pressed', k === id);
  $('teil').innerHTML = `<span class="mask"><span><b>${PARTS[id][0]}</b><p>${PARTS[id][1]}</p></span></span>`;
  if (move) { if (!reduced) gsap.from('#teil .mask>span', { yPercent: 100, duration: .45, ease: 'power3.out' }); if (explosion && explosion.value > .5) explosion.focus(id); }
};
const layoutParts = (p, open) => {
  const H = st.clientHeight, W = st.clientWidth; let y = 0;
  const list = ORDER.map(id => [id, p[id]]);
  const gap = 44, ys = list.map(([, q]) => q[1]);
  for (let i = 1; i < ys.length; i++) ys[i] = Math.max(ys[i], ys[i - 1] + gap);
  const over = ys.at(-1) - (H - 26); if (over > 0) { ys[ys.length - 1] -= over; for (let i = ys.length - 2; i >= 0; i--) ys[i] = Math.min(ys[i], ys[i + 1] - gap); }
  list.forEach(([id, q], i) => { const b = $('p-' + id); b.style.top = ys[i] + 'px'; b.style.opacity = open > .55 ? 1 : 0; b.style.pointerEvents = open > .55 ? '' : 'none'; b.style.setProperty('--l', Math.max(8, Math.min(W * .3, W - b.offsetWidth - q[0] - 6)) + 'px'); });
};
pickPart(part, false);

// Szenen erst bauen, wenn man in ihre Nähe kommt.
const whenNear = (el, f) => { const near = new IntersectionObserver(e => { if (e.some(x => x.isIntersecting)) { near.disconnect(); f(); } }, { rootMargin: '700px' }); near.observe(el); };
if (D3) {
  whenNear(st, () => {
    explosion = D3.exploded($('explosion'), { onLayout: layoutParts }); explodedPanel = createPanel(explosion); pushData(); explodedPanel(grab(fw.bild_von(0, 0, 0, 0)));
    if (!reduced) {
      explosion.open(.06); $('zerlegt').value = 6;
      const seen = new IntersectionObserver(e => { if (e.some(x => x.isIntersecting)) { seen.disconnect(); explosion.open(1, 1.8); gsap.to($('zerlegt'), { value: 100, duration: 1.8, ease: 'power2.inOut' }); } }, { threshold: .45 }); seen.observe(st);
    }
  });
  $('zerlegt').addEventListener('input', e => { gsap.killTweensOf(e.target); explosion?.focus(null); explosion?.open(e.target.value / 100); });
  whenNear($('dockszene'), () => { dock = D3.dock($('dockszene')); dockPanel = createPanel(dock); pushData(); dockPanel(sheet(tableSheet())); });
} else { for (const id of ['st-aufbau', 'dockszene']) $(id).hidden = true; }
$('heben').addEventListener('click', () => {
  docked = !docked; $('heben').textContent = docked ? 'Abnehmen' : 'Einsetzen'; dock?.lift(!docked);
  setTimeout(() => { pushData(); dockPanel?.(docked ? sheet(tableSheet()) : grab(fw.bild_von(0, 0, 0, 0))); if (docked) buzz(20); }, docked ? 620 : 300);
});

// ---------- Los
ticket(0); changed(); device?.enter();
if (!reduced) gsap.from('.hero h1 .mask>span', { yPercent: 100, duration: .8, stagger: .09, ease: 'power3.out' });
document.fonts?.ready.then(() => device?.stage.invalidate());
window.demo = { store, runShow, key };
})();
