// 3D-Szenen: das Gerät aus den CAD-Daten, einmal zum Bedienen, einmal zerlegt, einmal im Dock.
window.createScenes = async (reduced) => {
  const T = THREE;

  // ---------- Netze entpacken
  const { teile, daten } = MODELL;
  const packed = Uint8Array.from(atob(daten), c => c.charCodeAt(0));
  const raw = await new Response(new Blob([packed]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
  const geometries = {};
  for (const [name, p] of Object.entries(teile)) {
    const q = new Uint16Array(raw, p.o, p.v * 4), n = new Int8Array(raw, p.o + p.v * 8, p.v * 4);
    const pos = new Float32Array(p.v * 3), nor = new Int8Array(p.v * 3);
    for (let i = 0; i < p.v; i++) for (let k = 0; k < 3; k++) {
      pos[i * 3 + k] = p.lo[k] + q[i * 4 + k] / 65535 * p.s[k];
      nor[i * 3 + k] = n[i * 4 + k];
    }
    const g = new T.BufferGeometry();
    g.setAttribute('position', new T.BufferAttribute(pos, 3));
    g.setAttribute('normal', new T.BufferAttribute(nor, 3, true));
    g.setIndex(new T.BufferAttribute(new Uint16Array(raw, p.o + p.v * 12, p.i), 1));
    geometries[name] = g;
  }

  // Zusatzplatine: Vorder- und Rückseite bekommen das Bild aus den Fertigungsdaten.
  const board = geometries.zusatzplatine;
  {
    const pos = board.attributes.position, nor = board.attributes.normal, uv = new Float32Array(pos.count * 2);
    for (let i = 0; i < pos.count; i++) {
      const u = (pos.getX(i) + 0.8) / 36.8;
      uv[i * 2] = nor.getZ(i) > 0.5 ? 1 - u : u;
      uv[i * 2 + 1] = 1 - (pos.getY(i) + 3.95) / 61;
    }
    board.setAttribute('uv', new T.BufferAttribute(uv, 2));
    const sides = [[], [], []], ix = board.index.array;
    for (let i = 0; i < ix.length; i += 3) {
      const z = nor.getZ(ix[i]);
      sides[z < -0.5 ? 0 : z > 0.5 ? 1 : 2].push(ix[i], ix[i + 1], ix[i + 2]);
    }
    board.setIndex(sides.flat());
    let start = 0;
    sides.forEach((s, i) => { board.addGroup(start, s.length, i); start += s.length; });
  }

  // ---------- Werkstoffe
  const loader = new T.TextureLoader();
  const stages = [];
  const redrawAll = () => stages.forEach(s => s.invalidate());
  const photo = file => { const t = loader.load(file, redrawAll); t.colorSpace = T.SRGBColorSpace; t.anisotropy = 8; return t; };
  const mat = (color, roughness = 0.8, metalness = 0, extra = {}) => new T.MeshStandardMaterial({ color, roughness, metalness, ...extra });
  // Gedrucktes PA12: feine Körnung über die Normalen statt einer Textur.
  const grain = (m, amount) => {
    m.onBeforeCompile = sh => {
      sh.vertexShader = sh.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 vGrain;')
        .replace('#include <begin_vertex>', '#include <begin_vertex>\nvGrain = position;');
      sh.fragmentShader = sh.fragmentShader.replace('#include <common>', `#include <common>
varying vec3 vGrain;
vec3 grainHash(vec3 p){p=fract(p*vec3(.1031,.1030,.0973));p+=dot(p,p.yxz+33.33);return fract((p.xxy+p.yxx)*p.zyx);}`)
        .replace('#include <normal_fragment_maps>', `#include <normal_fragment_maps>
normal = normalize(normal + (grainHash(floor(vGrain*7.)) - .5) * ${amount.toFixed(3)});`);
    };
    return m;
  };
  const M = {
    shell: grain(mat('#4a5056', 0.82), 0.16), lid: grain(mat('#4a5056', 0.82), 0.16), dock: grain(mat('#5a6066', 0.85), 0.16),
    key: grain(mat('#d3d6d1', 0.6), 0.05), rec: grain(mat('#e04a28', 0.6), 0.05),
    glass: mat('#07080a', 0.16, 0), dark: mat('#17191b', 0.55), rubber: mat('#1f2224', 0.95),
    frame: grain(mat('#a9aea8', 0.9), 0.12), seal: mat('#2a2d30', 0.95), panel: mat('#dcded9', 0.5),
    pcb: mat('#191c1f', 0.5), chip: mat('#2c3034', 0.45), metal: mat('#c5c9cc', 0.32, 0.85), gold: mat('#d8ac5e', 0.34, 0.9),
    cell: mat('#c9ccc8', 0.38, 0.55), foil: mat('#c98a2b', 0.45, 0.1), foam: mat('#8a8c8f', 1),
    boardFront: mat('#ffffff', 0.45, 0, { map: photo('platine-vorn.jpg') }),
    boardBack: mat('#ffffff', 0.45, 0, { map: photo('platine-hinten.jpg') }),
  };
  const RULES = [
    ['frontschale', 'shell'], ['rueckdeckel', 'lid'], ['taste_rec', 'rec'], ['taste_', 'key'], ['schieberkappe', 'key'], ['scheibe', 'glass'],
    ['traeger', 'frame'], ['membran', 'seal'], ['schaum', 'foam'], ['schallmembran', 'panel'], ['dichtung', 'seal'], ['usb_stopfen', 'rubber'],
    ['fpc_buchse', 'chip'], ['touch_buchse', 'chip'], ['taster_', 'metal'], ['j6', 'panel'], ['j2', 'panel'], ['microsd', 'metal'], ['usb_c', 'metal'],
    ['mikrofon', 'metal'], ['antenne', 'panel'], ['esp32', 'chip'], ['spule', 'chip'], ['platinenschraube', 'metal'], ['platine', 'pcb'], ['display', 'panel'],
    ['flexleitung', 'foil'], ['bauteil', 'chip'], ['kontakt', 'gold'], ['fussplatine', 'pcb'], ['akku', 'cell'], ['motor', 'metal'], ['lautsprecher', 'dark'],
    ['deckelschraube', 'metal'], ['magnet', 'metal'], ['dock:dockplatine', 'pcb'], ['dock:stahl', 'metal'], ['dock:dockmagnet', 'metal'], ['dock:fuss', 'rubber'], ['dock:', 'dock'],
  ];
  const materialFor = name => M[RULES.find(r => name.startsWith(r[0]))[1]];

  // ---------- Anzeige als Textur: 128 x 296, vierfach vergrößert, damit die Pixel scharf bleiben
  const createScreen = () => {
    const c = document.createElement('canvas'); c.width = 512; c.height = 1184;
    const x = c.getContext('2d'); x.imageSmoothingEnabled = false; x.fillStyle = '#e9ebe8'; x.fillRect(0, 0, 512, 1184);
    const t = new T.CanvasTexture(c); t.colorSpace = T.SRGBColorSpace; t.anisotropy = 16;
    return { canvas: c, ctx: x, texture: t };
  };

  const OUTSIDE = /^(frontschale|rueckdeckel|taste_|schieberkappe|scheibe|lichtleiter|kontakt_|deckelschraube|bauteil_|usb_stopfen)/;
  const createDevice = (all, screen) => {
    const g = new T.Group(), parts = {};
    const led = new T.MeshStandardMaterial({ color: '#ffb7a3', emissive: '#ff3a12', emissiveIntensity: 0, roughness: 0.3 });
    for (const [name, geo] of Object.entries(geometries)) {
      if (name.startsWith('dock:') || name === 'anzeige' || (!all && !OUTSIDE.test(name))) continue;
      const m = new T.Mesh(geo, name === 'lichtleiter' ? led : name === 'zusatzplatine' ? [M.boardFront, M.boardBack, M.pcb] : materialFor(name));
      m.castShadow = m.receiveShadow = true;
      if (name === 'scheibe' && all) m.material = new T.MeshStandardMaterial({ color: '#07080a', roughness: 0.16 });
      m.name = name; parts[name] = m; g.add(m);
    }
    const plane = new T.Mesh(new T.PlaneGeometry(29.056, 66.896), new T.MeshBasicMaterial({ map: screen.texture }));
    plane.rotation.x = Math.PI; plane.position.set(17.6, 43.95, all ? -4.46 : -6.43); plane.name = 'anzeige';
    g.add(plane); parts.anzeige = plane;
    return { group: g, parts, led };
  };

  // ---------- Bühne: ein Renderer, zeichnet nur bei Bedarf und nur, wenn sichtbar
  const createStage = (canvas, { fov = 22, shadowSize = 90 } = {}) => {
    const renderer = new T.WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'low-power' });
    renderer.setPixelRatio(Math.min(devicePixelRatio || 1, 2));
    renderer.shadowMap.enabled = true; renderer.shadowMap.type = T.PCFShadowMap;
    const scene = new T.Scene(), camera = new T.PerspectiveCamera(fov, 1, 10, 2000);
    // Studio: große weiche Flächen als Umgebung.
    const room = new T.Scene(); room.background = new T.Color('#5c6063');
    const light = (w, h, x, y, z, v) => { const m = new T.Mesh(new T.PlaneGeometry(w, h), new T.MeshBasicMaterial({ color: new T.Color(v, v, v), side: T.DoubleSide })); m.position.set(x, y, z); m.lookAt(0, 0, 0); room.add(m); };
    light(8, 8, -6, 7, 5, 5); light(3, 9, 9, 1, 3, 3.2); light(9, 3, 0, -8, 4, 0.8);
    const pm = new T.PMREMGenerator(renderer); scene.environment = pm.fromScene(room, 0.04).texture; pm.dispose();
    const key = new T.DirectionalLight('#ffffff', 1.9); key.position.set(-70, 110, 150);
    key.castShadow = true; key.shadow.mapSize.set(2048, 2048); key.shadow.radius = 4; key.shadow.bias = -0.0006; key.shadow.normalBias = 0.25;
    Object.assign(key.shadow.camera, { left: -shadowSize, right: shadowSize, top: shadowSize, bottom: -shadowSize, near: 20, far: 460 });
    scene.add(key, key.target, new T.HemisphereLight('#ffffff', '#8b9094', 0.35));
    let dirty = true, visible = true, w = 0, h = 0;
    const stage = {
      renderer, scene, camera, key, onFrame: null, onResize: null,
      get size() { return [w, h]; },
      invalidate() { dirty = true; },
      project(v) { const p = v.clone().project(camera); return [(p.x + 1) / 2 * w, (1 - p.y) / 2 * h]; },
      frame() {
        if (!dirty || !visible || !w) return;
        dirty = false; renderer.render(scene, camera); stage.onFrame?.();
      },
    };
    const fit = () => {
      const r = canvas.parentElement.getBoundingClientRect(); w = r.width; h = r.height; if (!w || !h) return;
      renderer.setSize(w, h, false); camera.aspect = w / h; stage.onResize?.(w, h); camera.updateProjectionMatrix(); dirty = true;
    };
    stage.fit = fit;
    const sizeWatcher = new ResizeObserver(fit); sizeWatcher.observe(canvas.parentElement);
    const viewWatcher = new IntersectionObserver(e => { visible = e.at(-1).isIntersecting; dirty = true; }, { rootMargin: '120px' }); viewWatcher.observe(canvas);
    stages.push(stage);
    return stage;
  };
  (function loop() { stages.forEach(s => s.frame()); requestAnimationFrame(loop); })();

  const wallShadow = (stage, z, opacity) => {
    const m = new T.Mesh(new T.PlaneGeometry(900, 900), new T.ShadowMaterial({ opacity }));
    m.position.z = z; m.receiveShadow = true; stage.scene.add(m); return m;
  };
  // Waagrecht ziehen dreht. Senkrecht bleibt die Seite scrollbar (touch-action: pan-y).
  const dragToTurn = (canvas, pose, invalidate, { limit = Infinity, canStart = () => true, tilt = [-0.5, 0.6] } = {}) => {
    let last = null;
    canvas.addEventListener('pointerdown', e => { if (canStart(e)) { last = [e.clientX, e.clientY]; canvas.setPointerCapture(e.pointerId); gsap.killTweensOf(pose); } });
    canvas.addEventListener('pointermove', e => {
      if (!last) return;
      pose.yaw = Math.max(-limit, Math.min(limit, pose.yaw + (e.clientX - last[0]) * 0.009));
      if (e.pointerType === 'mouse') pose.pitch = Math.max(tilt[0], Math.min(tilt[1], pose.pitch + (e.clientY - last[1]) * 0.006));
      last = [e.clientX, e.clientY]; invalidate();
    });
    for (const t of ['pointerup', 'pointercancel']) canvas.addEventListener(t, () => { last = null; });
  };

  // ---------- Szene 1: bedienbares Gerät
  const live = (canvas, { onKey, onLayout }) => {
    const stage = createStage(canvas, { fov: 20 }), screen = createScreen(), dev = createDevice(false, screen);
    const holder = new T.Group(); dev.group.rotation.x = Math.PI; dev.group.position.set(-18, 40.7, 0.83); holder.add(dev.group); stage.scene.add(holder);
    wallShadow(stage, -15, 0.24);
    const home = { yaw: -0.5, pitch: 0.1 }, pose = { ...home };
    const glow = new T.PointLight('#ff4a20', 0, 60, 1.6); glow.position.set(46, 54, 2); dev.group.add(glow);
    let shift = 0;
    const apply = () => { holder.rotation.set(pose.pitch, pose.yaw, 0, 'XYZ'); holder.position.x = shift; stage.invalidate(); };
    stage.onResize = (w, h) => {
      const dist = 95.75 / 0.86 / 2 / Math.tan(stage.camera.fov * Math.PI / 360);
      stage.camera.position.set(0, 0, dist); stage.camera.lookAt(0, 0, 0);
      const worldW = 95.75 / 0.86 * w / h; shift = -worldW * (w < 560 ? 0.175 : 0.12); apply();
    };
    const anchors = { up: new T.Vector3(39.6, 11.3, 0.8), down: new T.Vector3(39.6, 24.6, 0.8), rec: new T.Vector3(39.6, 48.7, 0.8) };
    stage.onFrame = () => {
      const facing = Math.cos(holder.rotation.y + Math.PI / 2) ; // > 0: Tastenseite zeigt weg
      const out = { visible: -Math.sin(holder.rotation.y) > -0.05 && facing > -2 };
      for (const k in anchors) out[k] = stage.project(dev.group.localToWorld(anchors[k].clone()));
      onLayout(out);
    };
    const ray = new T.Raycaster(), keyMeshes = { taste_hoch: 'up', taste_runter: 'down', taste_rec: 'rec', lichtleiter: 'rec' };
    const hit = e => {
      const r = canvas.getBoundingClientRect(), pad = e.pointerType === 'mouse' ? [0] : [0, -9, 9, 16];
      for (const dx of pad) {
        ray.setFromCamera(new T.Vector2((e.clientX - r.left + dx) / r.width * 2 - 1, 1 - (e.clientY - r.top) / r.height * 2), stage.camera);
        const f = ray.intersectObjects(dev.group.children)[0]; if (f && keyMeshes[f.object.name]) return keyMeshes[f.object.name];
      }
      return null;
    };
    let pressed = null;
    canvas.addEventListener('pointerdown', e => { pressed = hit(e); if (pressed) { canvas.setPointerCapture(e.pointerId); onKey(pressed, true); } });
    for (const t of ['pointerup', 'pointercancel']) canvas.addEventListener(t, () => { if (pressed) onKey(pressed, false); pressed = null; });
    canvas.addEventListener('pointermove', e => { if (e.pointerType === 'mouse' && !e.buttons) canvas.style.cursor = hit(e) ? 'pointer' : 'grab'; });
    dragToTurn(canvas, pose, apply, { canStart: () => !pressed });
    const meshes = { up: ['taste_hoch'], down: ['taste_runter'], rec: ['taste_rec', 'lichtleiter'] };
    return {
      screen, stage,
      refresh() { screen.texture.needsUpdate = true; stage.invalidate(); },
      press(k, on) { meshes[k].forEach(n => gsap.to(dev.parts[n].position, { x: on ? -0.75 : 0, duration: reduced ? 0 : on ? 0.06 : 0.16, onUpdate: stage.invalidate })); },
      led(on) { gsap.to(dev.led, { emissiveIntensity: on ? 3 : 0, duration: 0.12, onUpdate: stage.invalidate }); gsap.to(glow, { intensity: on ? 900 : 0, duration: 0.12 }); },
      turn(yaw = home.yaw, pitch = home.pitch) { gsap.to(pose, { yaw, pitch, duration: reduced ? 0 : 0.9, ease: 'power3.inOut', onUpdate: apply }); },
      enter() { if (reduced) return; gsap.from(pose, { yaw: 0.9, pitch: 0.35, duration: 1.5, ease: 'power3.out', onUpdate: apply }); },
    };
  };

  // ---------- Szene 2: zerlegt, Schichten senkrecht gestapelt
  const LAYERS = [
    ['scheibe', -112, /^(scheibe)$/], ['frontschale', -82, /^(frontschale|taste_|lichtleiter|membran|schallmembran_mikrofon|dichtung_usb|usb_stopfen|schieberkappe)/],
    ['display', -48, /^(display|schaum_display|flexleitung|anzeige)/], ['traeger', -24, /^(traeger|schaum_mikrofon)/],
    ['zusatz', 28, /^(zusatzplatine|bauteil_)/], ['akku', 54, /^(akku|motor|lautsprecher|schaum_lautsprecher|schallmembran_lautsprecher|fussplatine|kontakt_|magnet_)/],
    ['dichtung', 72, /^dichtung_gehaeuse/], ['deckel', 92, /^(rueckdeckel|deckelschraube)/], ['haupt', 2, /./],
  ];
  const exploded = (canvas, { onLayout }) => {
    const stage = createStage(canvas, { fov: 17, shadowSize: 150 }), screen = createScreen(), dev = createDevice(true, screen);
    const flat = new T.Group(), turn = new T.Group();
    dev.group.rotation.x = Math.PI; dev.group.position.set(-18, 40.7, 0); flat.add(dev.group); flat.rotation.x = -Math.PI / 2; turn.add(flat); stage.scene.add(turn);
    stage.key.position.set(-120, 210, 90);
    const layerOf = {}, members = {};
    for (const n in dev.parts) { const l = LAYERS.find(x => x[2].test(n)); layerOf[n] = l; (members[l[0]] ??= []).push(dev.parts[n]); }
    const pose = { yaw: -0.62, pitch: 0.46, open: 1 };
    let focus = null;
    const apply = () => {
      const o = pose.open;
      for (const n in dev.parts) {
        const m = dev.parts[n], base = n === 'anzeige' ? (-6.43 * (1 - o) - 4.46 * o) : 0;
        m.position.z = base + layerOf[n][1] * o;
        if (/^(taste_|lichtleiter|membran)/.test(n)) m.position.x = (n.startsWith('membran') ? 5 : 11) * o;
        if (n === 'usb_stopfen') m.position.y = -11 * o;
      }
      dev.parts.scheibe.material.opacity = 1;
      turn.rotation.y = pose.yaw;
      const d = stage.dist || 600, c = Math.cos(pose.pitch), s = Math.sin(pose.pitch);
      stage.camera.position.set(0, d * s, d * c); stage.camera.lookAt(0, 0, 0);
      const [w, h] = stage.size; if (w) stage.camera.setViewOffset(w, h, w * (w < 560 ? 0.14 : 0.1), 0, w, h);
      stage.invalidate();
    };
    stage.onResize = (w, h) => {
      const t = Math.tan(stage.camera.fov * Math.PI / 360), a = w / h;
      stage.dist = Math.max(262 / 2 / t, (w < 560 ? 146 : 150) / 2 / t / a); apply();
    };
    stage.onFrame = () => {
      const out = {};
      for (const [id, dz] of LAYERS) {
        // Rechtester Punkt der Schicht: dort setzt die Linie zum Schild an.
        const [y0, y1, x1] = { scheibe: [8, 80, 34], frontschale: [-6, 87, 40], akku: [46, 83, 36], display: [2, 80, 36], dichtung: [-6, 87, 38], deckel: [-6, 87, 39] }[id] ?? [-4, 44, 35];
        const at = [[0, y0], [x1, y0], [0, y1], [x1, y1]].map(([x, y]) => stage.project(dev.group.localToWorld(new T.Vector3(x, y, dz * pose.open + (id === 'deckel' ? 5 : 0)))));
        out[id] = at.reduce((m, p) => p[0] > m[0] ? p : m);
      }
      onLayout(out, pose.open);
    };
    dragToTurn(canvas, pose, apply, { tilt: [0.15, 1.1] });
    return {
      screen, stage, refresh() { screen.texture.needsUpdate = true; stage.invalidate(); },
      open(v, dur = 0) { gsap.to(pose, { open: v, duration: reduced ? 0 : dur, ease: 'power2.inOut', onUpdate: apply }); if (!dur) apply(); },
      get value() { return pose.open; },
      focus(id) {
        // Die gewählte Schicht rückt ein Stück heraus.
        if (focus) members[focus].forEach(m => gsap.to(m.position, { y: m.name === 'usb_stopfen' ? -11 * pose.open : 0, duration: reduced ? 0 : 0.5, ease: 'power3.out', onUpdate: stage.invalidate }));
        focus = id;
        if (id) members[id].forEach(m => gsap.to(m.position, { y: 16 + (m.name === 'usb_stopfen' ? -11 : 0), duration: reduced ? 0 : 0.6, ease: 'power3.out', onUpdate: stage.invalidate }));
      },
    };
  };

  // ---------- Szene 3: Dock
  const dock = canvas => {
    const stage = createStage(canvas, { fov: 20, shadowSize: 130 }), screen = createScreen(), dev = createDevice(false, screen);
    const table = new T.Group(); table.rotation.x = -Math.PI / 2; table.position.set(-17.5, -52, 23);
    for (const [name, geo] of Object.entries(geometries)) if (name.startsWith('dock:')) { const m = new T.Mesh(geo, materialFor(name)); m.castShadow = m.receiveShadow = true; table.add(m); }
    const seat = new T.Matrix4().makeTranslation(0, 0, 22).multiply(new T.Matrix4().makeRotationX(255 * Math.PI / 180)).multiply(new T.Matrix4().makeTranslation(0, -88.55, -1.6));
    dev.group.matrixAutoUpdate = false; table.add(dev.group);
    const spin = new T.Group(); spin.add(table); stage.scene.add(spin);
    const floor = new T.Mesh(new T.PlaneGeometry(1200, 1200), new T.ShadowMaterial({ opacity: 0.28 })); floor.rotation.x = -Math.PI / 2; floor.position.y = -53.2; floor.receiveShadow = true; stage.scene.add(floor);
    stage.key.position.set(-110, 190, 120);
    const pose = { yaw: -0.5, pitch: 0.24, lift: 0 };
    const apply = () => {
      dev.group.matrix.copy(seat).multiply(new T.Matrix4().makeTranslation(0, -pose.lift, 0));
      spin.rotation.y = pose.yaw;
      const d = stage.dist || 500; stage.camera.position.set(0, d * Math.sin(pose.pitch), d * Math.cos(pose.pitch)); stage.camera.lookAt(0, 9, 0); stage.invalidate();
    };
    stage.onResize = (w, h) => { const t = Math.tan(stage.camera.fov * Math.PI / 360); stage.dist = Math.max(170 / 2 / t, 138 / 2 / t / (w / h)); apply(); };
    dragToTurn(canvas, pose, apply, { tilt: [0.05, 0.9] });
    return {
      screen, stage, refresh() { screen.texture.needsUpdate = true; stage.invalidate(); },
      lift(up) { gsap.to(pose, { lift: up ? 20 : 0, duration: reduced ? 0 : up ? 0.8 : 0.55, ease: up ? 'power3.out' : 'power4.in', onUpdate: apply }); },
    };
  };
  return { live, exploded, dock };
};
