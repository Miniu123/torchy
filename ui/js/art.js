// Procedurally generated pixel-art covers for version tiles. Every picture is
// drawn here from a seed (the version group) and a biome-like theme, so no
// third-party artwork is shipped or downloaded.

const hex = (h) => [parseInt(h.slice(1, 3), 16), parseInt(h.slice(3, 5), 16), parseInt(h.slice(5, 7), 16)];
const mix = (a, b, t) => [0, 1, 2].map((i) => Math.round(a[i] + (b[i] - a[i]) * t));

function hash(str) {
  let h = 2166136261;
  for (let i = 0; i < str.length; i++) {
    h ^= str.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

function rng(seed) {
  let a = seed || 1;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// Colours: sky top/bottom, far/mid hills, terrain top/fill/deep, water, extras.
const THEMES = {
  meadow: { sky: ['#5fb4ec', '#cdeeff'], far: '#8cc7b8', mid: '#5f9f58', top: '#79cf55', fill: '#8a5a33', deep: '#6f6f72', water: '#3d8fd6', tree: 'oak', sun: true, clouds: true },
  cherry: { sky: ['#8fc9f2', '#ffdcec'], far: '#c9b3d9', mid: '#7fb269', top: '#8fd36a', fill: '#8a5a33', deep: '#6f6f72', water: '#5aa6e0', tree: 'cherry', sun: true, clouds: true, petals: true },
  flowers: { sky: ['#6cc0f0', '#fff1c4'], far: '#a9cf9c', mid: '#6aa957', top: '#86d35b', fill: '#8a5a33', deep: '#6f6f72', water: '#3d8fd6', tree: 'birch', sun: true, clouds: true, flowers: true },
  copper: { sky: ['#e58a4e', '#ffd9a0'], far: '#c98b6a', mid: '#8c6a4f', top: '#9a7b5a', fill: '#6d5240', deep: '#4f4a48', water: null, tree: null, sun: true, clouds: false, building: 'copper' },
  sculk: { sky: ['#05080f', '#13243a'], far: '#1a2c3d', mid: '#16222e', top: '#0d4f5a', fill: '#262b33', deep: '#15181d', water: null, tree: null, stars: true, glow: '#2ee6d6' },
  mountains: { sky: ['#7fb3e6', '#e3f1ff'], far: '#c7d6e6', mid: '#7e8f9e', top: '#f4f8fb', fill: '#7d7f84', deep: '#5a5c61', water: '#4d86c9', tree: 'spruce', sun: true, clouds: true, peaks: true },
  caves: { sky: ['#1b1530', '#3c2d5c'], far: '#43356a', mid: '#2e2547', top: '#6b6f78', fill: '#4e5159', deep: '#33353b', water: '#2b5fa8', tree: null, stars: false, glow: '#c08cff', crystals: true },
  nether: { sky: ['#2a0707', '#7a1d10'], far: '#5a1612', mid: '#6e1b16', top: '#a8262a', fill: '#6e2320', deep: '#3d1414', water: '#ff7a1a', tree: 'fungus', stars: false, lava: true },
  ocean: { sky: ['#4fa9ec', '#d2f0ff'], far: '#9fd1e8', mid: '#5ea267', top: '#e7d9a0', fill: '#cdbb7a', deep: '#8f8a6a', water: '#1f6fbf', tree: 'palm', sun: true, clouds: true, sea: true },
  village: { sky: ['#0b1230', '#2b3d72'], far: '#2a3a5e', mid: '#23402f', top: '#3f7a3a', fill: '#5a3c22', deep: '#3f3f44', water: '#26477a', tree: 'oak', stars: true, moon: true, building: 'house' },
  canyon: { sky: ['#f29a5c', '#ffe1b3'], far: '#d99a73', mid: '#c56a3f', top: '#d98a4e', fill: '#b5533a', deep: '#8e3f2d', water: null, tree: 'cactus', sun: true, bands: ['#c4643a', '#e0a16a', '#b5533a', '#f0c48c'] },
  snowy: { sky: ['#9cc3e8', '#eef6ff'], far: '#d6e4f0', mid: '#a9bccc', top: '#ffffff', fill: '#8a6a4a', deep: '#6f7378', water: '#8fc3ea', tree: 'spruce', sun: false, clouds: true, snow: true },
  end: { sky: ['#06030c', '#271a3d'], far: '#20163a', mid: '#140d24', top: '#e8e3a6', fill: '#cfc98c', deep: '#a8a26c', water: null, tree: null, stars: true, pillars: true },
  jungle: { sky: ['#69bde0', '#d8f3e0'], far: '#5f9f7a', mid: '#2f7a3a', top: '#4fae3a', fill: '#6a4a2a', deep: '#5c5c60', water: '#2f8fae', tree: 'jungle', sun: true, clouds: true },
  retro: { sky: ['#7aa7ff', '#b8d4ff'], far: '#93b7a0', mid: '#5b8f3e', top: '#6fbf3f', fill: '#7a5230', deep: '#707070', water: '#2f5fe0', tree: 'oak', sun: true, clouds: true },
};

const BY_GROUP = {
  '1.21': 'copper', '1.20': 'cherry', '1.19': 'sculk', '1.18': 'mountains', '1.17': 'caves', '1.16': 'nether',
  '1.15': 'flowers', '1.14': 'village', '1.13': 'ocean', '1.12': 'flowers', '1.11': 'village', '1.10': 'snowy',
  '1.9': 'end', '1.8': 'ocean', '1.7': 'canyon', '1.6': 'meadow', '1.5': 'caves', '1.4': 'village',
  '1.3': 'canyon', '1.2': 'jungle', '1.1': 'meadow', '1.0': 'end', beta: 'retro', alpha: 'retro',
};
/** The main feature of old updates (Mojang published no key art for them),
 *  drawn big in front of the landscape on version tiles and banners. */
const HERO = {
  '1.11': 'mansion', '1.10': 'polarbear', '1.9': 'endcity', '1.8': 'monument', '1.7': 'flowerfield', '1.6': 'horse',
  '1.5': 'redstone', '1.4': 'pumpkins', '1.3': 'desertTemple', '1.2': 'jungleTemple',
};
const FALLBACK = ['meadow', 'cherry', 'flowers', 'jungle', 'ocean', 'mountains', 'snowy', 'canyon'];

export function themeFor(key) {
  if (BY_GROUP[key]) return BY_GROUP[key];
  if (/^w\d+/.test(key)) return 'village';
  return FALLBACK[hash(key) % FALLBACK.length];
}

/** Smooth 1-D noise: sum of sines with random phases. */
function heights(rand, w, base, amp, freq) {
  const p = [rand() * 6.28, rand() * 6.28, rand() * 6.28];
  const out = [];
  for (let x = 0; x < w; x++) {
    const v = Math.sin(x * freq + p[0]) * 0.55 + Math.sin(x * freq * 2.3 + p[1]) * 0.3 + Math.sin(x * freq * 5.1 + p[2]) * 0.15;
    out.push(Math.round(base + v * amp));
  }
  return out;
}

/** Mark a colour as a light source: at night it is redrawn at full brightness
 *  (with a soft halo) after the scene has been darkened. */
const lit = (c) => Object.assign(c, { lit: true });
const NIGHT = [12, 18, 46];

function paint(key, w, h, theme) {
  const t = THEMES[theme] || THEMES[themeFor(key)];
  const rand = rng(hash(`${key}:${w}x${h}`));
  const px = new Uint8ClampedArray(w * h * 4);
  // Day landscapes are drawn as night scenes (the launcher's night theme):
  // themes that are already dark (stars, lava, caves) stay as they are.
  const night = !t.stars && !t.lava && !t.crystals;
  const sky = new Uint8Array(w * h); // 1 = still plain sky (not darkened later)
  let skyPhase = true;
  const lights = [];
  const set = (x, y, c, a = 1) => {
    if (x < 0 || y < 0 || x >= w || y >= h) return;
    sky[y * w + x] = skyPhase ? 1 : 0;
    const i = (y * w + x) * 4;
    if (a >= 1) { px[i] = c[0]; px[i + 1] = c[1]; px[i + 2] = c[2]; } else {
      px[i] = px[i] + (c[0] - px[i]) * a; px[i + 1] = px[i + 1] + (c[1] - px[i + 1]) * a; px[i + 2] = px[i + 2] + (c[2] - px[i + 2]) * a;
    }
    px[i + 3] = 255;
  };
  const rect = (x0, y0, rw, rh, c, a) => { if (c.lit && night && !skyPhase && a === undefined) lights.push([x0, y0, rw, rh, c]); for (let y = y0; y < y0 + rh; y++) for (let x = x0; x < x0 + rw; x++) set(x, y, c, a); };
  const s = Math.max(1, Math.round(h / 52)); // block size grows with the canvas

  // Sky in hard bands.
  let skyA = hex(t.sky[0]); let skyB = hex(t.sky[1]);
  if (night) { skyA = mix(skyA, [4, 6, 20], 0.86); skyB = mix(skyB, [34, 42, 84], 0.74); }
  const bands = 7;
  for (let y = 0; y < h; y++) {
    const band = Math.min(bands - 1, Math.floor((y / (h * 0.75)) * bands));
    const c = mix(skyA, skyB, band / (bands - 1));
    for (let x = 0; x < w; x++) set(x, y, c);
  }
  if (t.stars || night) {
    const n = (w * h) / (night ? 140 : 60);
    for (let i = 0; i < n; i++) set(Math.floor(rand() * w), Math.floor(rand() * h * (night ? 0.5 : 0.6)), [255, 255, 240], 0.4 + rand() * 0.6);
  }
  const orbX = Math.floor(w * (0.15 + rand() * 0.6)); const orbY = Math.floor(h * (0.08 + rand() * 0.12));
  if (t.sun && !night) { rect(orbX - s, orbY - s, 6 * s, 6 * s, [255, 244, 190], 0.35); rect(orbX, orbY, 4 * s, 4 * s, [255, 250, 215]); }
  if (t.moon || night) {
    if (night) { rect(orbX - 2 * s, orbY - 2 * s, 8 * s, 8 * s, [190, 200, 255], 0.07); rect(orbX - s, orbY - s, 6 * s, 6 * s, [210, 215, 255], 0.12); }
    rect(orbX, orbY, 4 * s, 4 * s, [236, 236, 250]); rect(orbX + s, orbY + s, s, s, [200, 200, 220]);
    if (night) rect(orbX + 2 * s, orbY + 2 * s, s, s, [214, 214, 232]);
  }
  if (t.clouds) {
    const cc = night ? [92, 102, 146] : [255, 255, 255]; const ca = night ? 0.45 : 0.75;
    for (let i = 0; i < 3 + Math.floor(rand() * 3); i++) {
      const cx = Math.floor(rand() * w); const cy = Math.floor(h * (0.05 + rand() * 0.3)); const cw = (4 + Math.floor(rand() * 8)) * s;
      rect(cx, cy, cw, s, cc, ca);
      rect(cx + s, cy - s, cw - 3 * s, s, cc, ca);
    }
  }
  skyPhase = false;

  // Background layers.
  const sky0 = mix(skyA, skyB, 0.8);
  const farC = mix(hex(t.far), sky0, 0.25);
  const portrait = h > w;
  const far = heights(rand, w, h * ((t.peaks ? 0.42 : 0.5) - (portrait ? 0.08 : 0)), h * (t.peaks ? 0.14 : 0.07), 0.08 * 52 / h);
  for (let x = 0; x < w; x++) {
    for (let y = far[x]; y < h; y++) set(x, y, farC);
    if (t.peaks && far[x] < h * 0.4) for (let y = far[x]; y < far[x] + 2 * s; y++) set(x, y, [245, 250, 255]);
  }
  if (t.pillars) {
    for (let i = 0; i < 4; i++) {
      const pxl = Math.floor(rand() * w); const ph = Math.floor(h * (0.25 + rand() * 0.25));
      rect(pxl, h - ph - Math.floor(h * 0.25), 3 * s, ph + Math.floor(h * 0.25), [22, 14, 34]);
      rect(pxl + s, h - ph - Math.floor(h * 0.25) - s, s, s, [200, 120, 255]);
    }
  }
  const midC = hex(t.mid);
  const mid = heights(rand, w, h * (portrait ? 0.52 : 0.6), h * 0.06, 0.12 * 52 / h);
  for (let x = 0; x < w; x++) for (let y = mid[x]; y < h; y++) set(x, y, midC);

  // Foreground terrain: blocky columns.
  const base = h * ((t.sea ? 0.76 : 0.72) - (portrait ? 0.08 : 0));
  const ground = [];
  const raw = heights(rand, Math.ceil(w / s), base / s, (h * 0.07) / s, 0.35);
  for (let x = 0; x < w; x++) ground.push(Math.round(raw[Math.floor(x / s)]) * s);
  const waterLevel = t.water ? Math.round((base + h * (t.sea ? -0.02 : 0.03)) / s) * s : null;
  const top = hex(t.top); const fill = hex(t.fill); const deep = hex(t.deep);
  for (let x = 0; x < w; x++) {
    const g = ground[x];
    for (let y = g; y < h; y++) {
      const d = y - g;
      let c = d < s * 2 ? top : d < s * 6 ? fill : deep;
      if (t.bands && d >= s * 2) c = hex(t.bands[Math.floor((y / s) % t.bands.length)]);
      if (d >= s * 6 && rand() < 0.03) c = mix(c, [255, 255, 255], 0.35);
      set(x, y, c);
    }
    if (t.snow) set(x, g, [255, 255, 255]);
    if (waterLevel !== null && g > waterLevel) {
      for (let y = waterLevel; y < g; y++) set(x, y, hex(t.water), t.lava ? 1 : 0.85);
      set(x, waterLevel, mix(hex(t.water), [255, 255, 255], t.lava ? 0.4 : 0.35));
    }
  }
  if (t.lava) for (let x = 0; x < w; x++) if (rand() < 0.05) rect(x, ground[x] - s * 4, s, s * 4, [255, 160, 40], 0.5);
  if (t.glow) for (let i = 0; i < w / 6; i++) { const x = Math.floor(rand() * w); set(x, ground[x] + Math.floor(rand() * 4 * s), hex(t.glow)); }

  // Decorations.
  const surface = (x) => ground[Math.max(0, Math.min(w - 1, x))];
  const dry = (x) => waterLevel === null || surface(x) <= waterLevel;
  const tree = (x, kind, q = s, gnd = surface, wet = dry) => {
    const g = gnd(x + q);
    if (!wet(x + q)) return;
    const r = (dx, dy, rw, rh, c) => rect(x + dx * q, g - dy * q, rw * q, rh * q, c);
    if (kind === 'cactus') { r(0, 5, 2, 5, [74, 140, 60]); r(-1, 3, 1, 2, [74, 140, 60]); r(2, 4, 1, 2, [74, 140, 60]); return; }
    if (kind === 'fungus') { r(1, 4, 1, 4, [120, 40, 60]); r(-1, 6, 5, 2, [190, 30, 50]); r(0, 7, 3, 1, [210, 50, 60]); return; }
    if (kind === 'palm') { r(1, 6, 1, 6, [140, 100, 60]); r(-1, 7, 5, 1, [70, 160, 70]); r(-2, 6, 1, 1, [70, 160, 70]); r(3, 6, 1, 1, [70, 160, 70]); return; }
    const trunk = kind === 'birch' ? [225, 225, 215] : kind === 'cherry' ? [92, 52, 60] : [107, 74, 43];
    const leaves = { oak: [63, 143, 58], birch: [92, 148, 58], cherry: [244, 166, 200], spruce: [47, 93, 58], jungle: [40, 130, 40] }[kind] || [63, 143, 58];
    const dark = mix(leaves, [0, 0, 0], 0.18);
    if (kind === 'spruce') {
      r(1, 2, 1, 2, trunk);
      r(-1, 3, 5, 1, dark); r(-1, 4, 5, 1, leaves); r(0, 5, 3, 1, dark); r(0, 6, 3, 1, leaves); r(1, 7, 1, 1, leaves);
      if (t.snow) { r(-1, 4, 1, 1, [255, 255, 255]); r(3, 4, 1, 1, [255, 255, 255]); r(1, 7, 1, 1, [255, 255, 255]); }
      return;
    }
    const th = kind === 'jungle' ? 7 : 4;
    r(1, th, 1, th, trunk);
    if (kind === 'birch') r(1, th - 1, 1, 1, [40, 40, 40]);
    r(-1, th + 2, 5, 2, leaves);
    r(0, th + 3, 3, 1, leaves);
    r(-1, th + 1, 5, 1, dark);
  };
  if (t.tree) {
    const n = Math.max(2, Math.floor(w / (12 * s)));
    for (let i = 0; i < n; i++) tree(Math.floor((i + 0.2 + rand() * 0.6) * (w / n)), t.tree);
  }
  if (portrait && !t.sea) {
    // Near layer (and one big tree where the theme has trees), for depth.
    const q = s * 2;
    const nearH = heights(rand, Math.ceil(w / q), (h * 0.9) / q, 1.2, 0.5);
    const near = []; for (let x = 0; x < w; x++) near.push(Math.round(nearH[Math.floor(x / q)]) * q);
    const ntop = mix(top, [255, 255, 255], 0.12); const nfill = mix(fill, [0, 0, 0], 0.15);
    for (let x = 0; x < w; x++) for (let y = near[x]; y < h; y++) set(x, y, y - near[x] < q ? ntop : nfill);
    const hx = rand() < 0.5 ? Math.floor(w * 0.1) : Math.floor(w * 0.6);
    if (t.tree) tree(hx, t.tree, q, (x) => near[Math.max(0, Math.min(w - 1, x))], () => true);
    if (t.glow) for (let x = 0; x < w; x += q) if (rand() < 0.25) rect(x, near[x], q, q / 2, hex(t.glow));
    if (t.snow) for (let x = 0; x < w; x++) set(x, near[x], [255, 255, 255]);
  }
  if (t.flowers) for (let x = 0; x < w; x += s) if (rand() < 0.18 && dry(x)) set(x, surface(x) - s, rand() < 0.5 ? [250, 220, 60] : [230, 90, 120]);
  if (t.petals) for (let i = 0; i < w / 4; i++) set(Math.floor(rand() * w), Math.floor(rand() * h * 0.7), [255, 190, 220], 0.8);
  if (t.crystals) for (let i = 0; i < w / 8; i++) { const x = Math.floor(rand() * w); rect(x, surface(x) - 2 * s, s, 2 * s, hex(t.glow)); }
  if (t.building === 'copper') {
    const bx = Math.floor(w * (0.3 + rand() * 0.3)); const bw = 12 * s; const bh = Math.floor(h * 0.28);
    const g = Math.min(...ground.slice(bx, bx + bw));
    rect(bx, g - bh, bw, bh, [196, 106, 60]);
    rect(bx, g - bh, bw, s, [79, 165, 138]);
    for (let yy = g - bh + 3 * s; yy < g - s; yy += 4 * s) for (let xx = bx + 2 * s; xx < bx + bw - s; xx += 4 * s) rect(xx, yy, 2 * s, 2 * s, night && rand() < 0.6 ? lit([255, 196, 104]) : [92, 58, 40]);
    rect(bx + bw / 2 - s | 0, g - 4 * s, 2 * s, 4 * s, [60, 40, 30]);
    for (let x = bx; x < bx + bw; x++) for (let y = g; y < g + s; y++) set(x, y, [120, 120, 125]);
  }
  const hero = theme ? null : HERO[key];
  if (t.building === 'house' && hero !== 'mansion') {
    for (let k = 0; k < 2; k++) {
      const bx = Math.floor(w * (0.15 + k * 0.45 + rand() * 0.15)); const bw = 8 * s;
      const g = Math.min(...ground.slice(bx, bx + bw));
      rect(bx, g - 5 * s, bw, 5 * s, [150, 110, 70]);
      for (let i = 0; i < 3; i++) rect(bx - s + i * s, g - (6 + i) * s, bw + 2 * s - 2 * i * s, s, [90, 60, 40]);
      rect(bx + 2 * s, g - 3 * s, 2 * s, 2 * s, lit([255, 210, 110]));
      rect(bx + 5 * s, g - 3 * s, s, 3 * s, [70, 45, 30]);
    }
  }
  if (hero) drawHero(hero, { w, h, s, set, rect, rand, ground, waterLevel, water: t.water ? hex(t.water) : null, portrait });
  if (night) {
    // Moonlight: darken and cool everything that is not sky, then light the lamps.
    for (let p = 0; p < w * h; p++) {
      if (sky[p]) continue;
      const i = p * 4;
      px[i] += (NIGHT[0] - px[i]) * 0.58; px[i + 1] += (NIGHT[1] - px[i + 1]) * 0.58; px[i + 2] += (NIGHT[2] - px[i + 2]) * 0.56;
    }
    for (const [x0, y0, rw, rh, c] of lights) rect(x0 - s, y0 - s, rw + 2 * s, rh + 2 * s, c, 0.14);
    for (const [x0, y0, rw, rh, c] of lights) rect(x0, y0, rw, rh, c, 1);
    // Fireflies over grass and trees.
    if (t.tree || t.flowers) {
      for (let i = 0; i < w / (10 * s); i++) {
        const x = Math.floor(rand() * w); const y = surface(x) - Math.floor((1 + rand() * 6) * s);
        if (!dry(x)) continue;
        rect(x - s, y - s, 3 * s, 3 * s, [220, 255, 120], 0.12);
        set(x, y, [236, 255, 150]);
      }
    }
  }
  return new ImageData(px, w, h);
}

/** Big foreground motif. Sizes are in blocks of `q` pixels. */
function drawHero(kind, { w, h, s, set, rect, rand, ground, waterLevel, water, portrait }) {
  // Bigger on posters (portrait tiles), like the main motif of key art.
  const q = portrait ? Math.max(1, Math.round(s * 1.5)) : s;
  const cx = Math.floor(portrait ? w * 0.5 : w * 0.66);
  const baseAt = (x) => (portrait ? Math.round(h * 0.9 / q) * q : ground[Math.max(0, Math.min(w - 1, x))]);
  const R = (x, y, bw, bh, c, a) => rect(x, y, bw * q, bh * q, c, a);
  const shade = (c, k) => c.map((v) => Math.max(0, Math.min(255, Math.round(v * k))));
  if (kind === 'mansion') {
    const bw = Math.min(26, Math.floor(w / q) - 4); const x0 = cx - Math.floor(bw / 2) * q; const g = baseAt(cx);
    const wall = [70, 45, 24]; const trim = [205, 196, 172]; const roof = [42, 28, 18];
    R(x0, g - q, bw, 1, [112, 112, 116]);
    R(x0, g - 11 * q, bw, 10, wall);
    for (let i = 0; i <= bw; i += 5) R(x0 + i * q, g - 11 * q, 1, 10, trim);
    R(x0, g - 6 * q, bw, 1, trim);
    for (let i = 2; i < bw - 1; i += 5) { R(x0 + i * q, g - 9 * q, 2, 2, lit([255, 206, 110])); R(x0 + i * q, g - 4 * q, 2, 2, lit([255, 206, 110])); }
    R(x0 - q, g - 12 * q, bw + 2, 1, roof); R(x0 + q, g - 13 * q, bw - 2, 1, roof); R(x0 + 3 * q, g - 14 * q, bw - 6, 1, shade(roof, 1.25));
    R(cx - q, g - 4 * q, 2, 3, [40, 26, 14]);
  } else if (kind === 'polarbear') {
    const g = baseAt(cx); const fur = [242, 242, 236]; const dark = [205, 205, 200]; const x0 = cx - 6 * q;
    R(x0, g - 7 * q, 10, 5, fur); R(x0, g - 3 * q, 10, 1, dark);
    for (const lx of [0, 3, 6, 8]) R(x0 + lx * q, g - 2 * q, 2, 2, lx % 2 ? dark : fur);
    R(x0 + 9 * q, g - 9 * q, 4, 4, fur); R(x0 + 12 * q, g - 7 * q, 2, 2, [225, 225, 220]); R(x0 + 13 * q, g - 7 * q, 1, 1, [30, 30, 30]);
    R(x0 + 11 * q, g - 8 * q, 1, 1, [30, 30, 30]); R(x0 + 9 * q, g - 10 * q, 1, 1, fur); R(x0 + 12 * q, g - 10 * q, 1, 1, fur);
    for (let i = 0; i < 4; i++) R(x0 - 6 * q + i * 2 * q, g - q, 1, 1, [230, 90, 30]);
  } else if (kind === 'endcity') {
    const g = baseAt(cx); const pur = [169, 122, 169]; const light = [196, 156, 196]; const th = Math.min(22, Math.floor(h / q * 0.62));
    R(cx - 3 * q, g - th * q, 6, th, pur);
    for (let y = 3; y < th; y += 4) R(cx - 3 * q, g - y * q, 6, 1, light);
    for (let y = 5; y < th - 2; y += 6) R(cx - q, g - y * q, 2, 2, [52, 26, 64]);
    R(cx - 5 * q, g - (th + 2) * q, 10, 2, light); R(cx - 4 * q, g - (th + 3) * q, 8, 1, pur);
    R(cx + 3 * q, g - Math.floor(th * 0.55) * q, 4, 2, light);
    R(cx - 8 * q, g - Math.floor(th * 0.35) * q, 5, 2, light); R(cx - 6 * q, g - Math.floor(th * 0.35) * q, 1, Math.floor(th * 0.35), pur);
  } else if (kind === 'monument') {
    const g = (waterLevel ?? baseAt(cx)) + 5 * q; const pr = [96, 158, 150]; const dk = [58, 108, 106]; const lamp = lit([210, 245, 236]);
    const tiers = [[26, 4], [18, 4], [10, 4]]; let y = g;
    for (const [tw, tt] of tiers) {
      const bw = Math.min(tw, Math.floor(w / q) - 2); const x0 = cx - Math.floor(bw / 2) * q;
      R(x0, y - tt * q, bw, tt, pr); R(x0, y - q, bw, 1, dk);
      for (let i = 2; i < bw - 1; i += 4) R(x0 + i * q, y - 3 * q, 1, 1, lamp);
      y -= tt * q;
    }
    if (waterLevel !== null && water) for (let yy = waterLevel; yy < g; yy++) for (let x = 0; x < w; x++) set(x, yy, water, 0.35);
  } else if (kind === 'flowerfield') {
    for (let x = 0; x < w; x += q) {
      const g = baseAt(x); if (rand() < 0.55) R(x, g - q, 1, 1, [[250, 220, 60], [230, 80, 110], [240, 240, 255], [160, 110, 230], [255, 150, 60]][Math.floor(rand() * 5)]);
    }
  } else if (kind === 'horse') {
    const g = baseAt(cx); const coat = [134, 86, 48]; const mane = [58, 36, 22]; const x0 = cx - 6 * q;
    R(x0, g - 8 * q, 9, 4, coat);
    for (const lx of [0, 2, 6, 8]) R(x0 + lx * q, g - 4 * q, 1, 4, shade(coat, 0.85));
    R(x0 + 8 * q, g - 11 * q, 2, 4, coat); R(x0 + 8 * q, g - 12 * q, 5, 2, coat); R(x0 + 12 * q, g - 11 * q, 1, 1, [40, 26, 16]);
    R(x0 + 7 * q, g - 12 * q, 1, 4, mane); R(x0 + 10 * q, g - 11 * q, 1, 1, [20, 20, 20]); R(x0 - q, g - 8 * q, 1, 4, mane);
    R(x0 + 2 * q, g - 9 * q, 4, 1, [150, 40, 40]);
  } else if (kind === 'redstone') {
    const g = baseAt(cx); const red = [210, 24, 18];
    for (let x = 0; x < w; x += q) if (x % (2 * q) === 0) R(x, g - q, 1, 1, red, 0.9);
    for (const [dx, on] of [[-9, true], [-3, false], [3, true]]) {
      R(cx + dx * q, g - 5 * q, 5, 4, [92, 60, 40]); R(cx + (dx + 1) * q, g - 4 * q, 3, 2, on ? lit([255, 210, 120]) : [120, 70, 50]);
      if (on) R(cx + (dx - 1) * q, g - 6 * q, 7, 6, [255, 190, 90], 0.12);
    }
    R(cx + 9 * q, g - 5 * q, 1, 4, [120, 80, 50]); R(cx + 9 * q, g - 6 * q, 1, 1, lit([255, 60, 40]));
  } else if (kind === 'pumpkins') {
    const g = baseAt(cx);
    for (const dx of [-9, -2, 5]) {
      const x0 = cx + dx * q; const sz = dx === -2 ? 6 : 4;
      R(x0, g - sz * q, sz, sz, [222, 124, 22]); R(x0 + Math.floor(sz / 2) * q, g - (sz + 1) * q, 1, 1, [80, 110, 40]);
      R(x0 + q, g - (sz - 1) * q, 1, 1, lit([255, 232, 100])); R(x0 + (sz - 2) * q, g - (sz - 1) * q, 1, 1, lit([255, 232, 100]));
      R(x0 + q, g - 2 * q, sz - 2, 1, lit([255, 232, 100]));
      R(x0 - q, g - (sz + 1) * q, sz + 2, sz + 1, [255, 170, 60], 0.12);
    }
  } else if (kind === 'desertTemple' || kind === 'jungleTemple') {
    const g = baseAt(cx); const desert = kind === 'desertTemple';
    const c = desert ? [218, 202, 142] : [104, 116, 96]; const accent = desert ? [204, 112, 52] : [70, 128, 56];
    const tiers = [[24, 4], [16, 4], [8, 4]]; let y = g;
    for (const [tw, tt] of tiers) {
      const bw = Math.min(tw, Math.floor(w / q) - 2); const x0 = cx - Math.floor(bw / 2) * q;
      R(x0, y - tt * q, bw, tt, c); R(x0, y - 2 * q, bw, 1, accent);
      if (!desert) for (let i = 0; i < bw; i++) if (rand() < 0.3) R(x0 + i * q, y - tt * q, 1, 1, accent);
      y -= tt * q;
    }
    R(cx - q, g - 3 * q, 2, 3, desert ? [120, 80, 40] : [30, 30, 30]);
  }
}

const cache = new Map();

/** Draw a cover into a canvas (its width/height are the pixel resolution).
 * `key` seeds the picture; `theme` overrides the theme picked from the key. */
export function drawCover(canvas, key, theme) {
  const id = `${key}:${theme || ''}:${canvas.width}x${canvas.height}`;
  if (!cache.has(id)) {
    if (cache.size > 400) cache.clear();
    cache.set(id, paint(key, canvas.width, canvas.height, theme));
  }
  canvas.getContext('2d').putImageData(cache.get(id), 0, 0);
}

/** New <canvas> element with the cover drawn in it. */
export function coverCanvas(key, w, h, cls, theme) {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  c.className = cls;
  c.setAttribute('aria-hidden', 'true');
  drawCover(c, key, theme);
  return c;
}

/** Themes a profile can pick, with labels for the UI (same list as the backend). */
export const THEME_LABELS = {
  meadow: 'Łąka', cherry: 'Wiśnie', flowers: 'Kwiaty', copper: 'Miedź', sculk: 'Głębia', mountains: 'Góry',
  caves: 'Groty', nether: 'Nether', ocean: 'Ocean', village: 'Wioska nocą', canyon: 'Kanion', snowy: 'Śnieg',
  end: 'End', jungle: 'Dżungla', retro: 'Retro',
};
