// PixAlbum brand v2: vector redraw of the owner-supplied logo (brand/source/app-icon-original.png)
// and loading banner (brand/source/loading-banner-original.png).
// usage: node brand/src/generate.mjs <toolsDir> <brandDir>
//   toolsDir holds node_modules with: opentype.js @resvg/resvg-js @fontsource/poppins
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';

const [, , toolsDir, outDir] = process.argv;
if (!toolsDir || !outDir) { console.error('usage: node generate.mjs <toolsDir> <brandDir>'); process.exit(1); }
const require = createRequire(path.join(toolsDir, 'package.json'));
const opentype = require('opentype.js');
const { Resvg } = require('@resvg/resvg-js');

const fontFile = (w, ext) => path.join(toolsDir, 'node_modules', '@fontsource', 'poppins', 'files', `poppins-latin-${w}-normal.${ext}`);
function loadFont(p) { const b = fs.readFileSync(p); return opentype.parse(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength)); }
const F = { 300: loadFont(fontFile(300, 'woff')), 400: loadFont(fontFile(400, 'woff')), 600: loadFont(fontFile(600, 'woff')) };

const C = {
  charcoal: '#151417', ink: '#0F0E10', graphite: '#3A383F', slate: '#5B5862', mist: '#CFCDD2',
  white: '#F7F1EB', gold: '#F8B929', amber: '#F39C12', sunbeam: '#FFC93C', ember: '#D9822B',
  g900: '#1E1E1E', g800: '#2A2A2A', g700: '#3A3A3A',
};
const r = (n) => Math.round(n * 100) / 100;
const doc = (vb, inner) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}">${inner}</svg>`;

// ---------- text → outlines ----------
function shape(font, text, size, { x = 0, tracking = 0 } = {}) {
  const glyphs = font.stringToGlyphs(text); const sc = size / font.unitsPerEm; const x0 = x;
  const parts = []; let x1 = Infinity, y1 = Infinity, x2 = -Infinity, y2 = -Infinity;
  glyphs.forEach((g, i) => {
    const p = g.getPath(x, 0, size); const b = p.getBoundingBox();
    if (b.x2 > b.x1) { x1 = Math.min(x1, b.x1); y1 = Math.min(y1, b.y1); x2 = Math.max(x2, b.x2); y2 = Math.max(y2, b.y2); }
    parts.push(p.toPathData(2));
    if (i < glyphs.length - 1) x += g.advanceWidth * sc + font.getKerningValue(g, glyphs[i + 1]) * sc + tracking * size;
    else x += g.advanceWidth * sc;
  });
  return { d: parts.join(''), end: x, advance: x - x0, bbox: { x1, y1, x2, y2 } };
}
function word(size) { // "Pix" SemiBold + "Album" Regular, as in the banner
  const a = shape(F[600], 'Pix', size);
  const b = shape(F[400], 'Album', size, { x: a.end + size * 0.004 });
  return { d: a.d + b.d, bbox: { x1: a.bbox.x1, y1: Math.min(a.bbox.y1, b.bbox.y1), x2: b.bbox.x2, y2: Math.max(a.bbox.y2, b.bbox.y2) } };
}
function label(text, x, y, size, color, weight = 400, anchor = 'start') {
  const s = shape(F[weight], text, size);
  const dx = anchor === 'middle' ? -s.advance / 2 : anchor === 'end' ? -s.advance : 0;
  return `<path transform="translate(${r(x + dx)} ${r(y)})" d="${s.d}" fill="${color}"/>`;
}
const box = (b, pad) => ({ x: b.x1 - pad, y: b.y1 - pad, w: b.x2 - b.x1 + 2 * pad, h: b.y2 - b.y1 + 2 * pad });
const vb = (b) => `${r(b.x)} ${r(b.y)} ${r(b.w)} ${r(b.h)}`;

// ---------- the mark, traced from the owner's icon (source pixel space of app-icon-original.png) ----------
const GLYPH = 'M106 339L106 166Q106 160.2 111.9 159.3L307.6 127.8C325 125 339.3 137.1 339.3 154.7L339.3 247'
  + 'C339.3 263.5 326 279.6 309.8 282.7L165.5 310.4Q159.5 311.6 159.5 305.5L159.5 297Q159.5 292.5 162.3 289.4'
  + 'L222.7 221.3Q228.7 214.6 235.4 220.6L276 256.6C290 271 313.3 273 313.3 250L313.3 172'
  + 'C313.3 162.1 305.4 155.6 295.7 157.6L157.4 185.5C148.8 187.3 141.7 195.9 141.7 204.7L141.7 314'
  + 'C141.7 330 125 343.5 107.3 344Q106 344.2 106 339Z';
const FLAP = 'M104 178L104 165Q104 159 109.5 156.4L248 92.6C257 88.5 270 95 270 106L270 112L112 158Z';
const SUN = { cx: 276.7, cy: 207.7, rr: 18 };
const BB = { x1: 104, y1: 91.3, x2: 339.3, y2: 344.2 }; // glyph bounds incl. flap
const BC = { x: (BB.x1 + BB.x2) / 2, y: (BB.y1 + BB.y2) / 2 };
const GW = 339.3 - 106; // width of the white glyph
const place = (cx, cy, k) => `translate(${r(cx)} ${r(cy)}) scale(${Math.round(k * 10000) / 10000}) translate(${-r(BC.x)} ${-r(BC.y)})`;

function markParts(id, variant, { depth = false } = {}) {
  const mono = variant === 'monoInk' || variant === 'monoWhite';
  const glyphFill = { dark: `url(#${id}w)`, light: C.charcoal, monoInk: C.ink, monoWhite: '#FFFFFF' }[variant];
  const flapFill = mono ? glyphFill : `url(#${id}g)`;
  let defs = `<linearGradient id="${id}w" gradientUnits="userSpaceOnUse" x1="106" y1="128" x2="339" y2="344"><stop offset="0" stop-color="#FCF8F3"/><stop offset="1" stop-color="#EEE5DC"/></linearGradient>`
    + `<linearGradient id="${id}g" gradientUnits="userSpaceOnUse" x1="106" y1="172" x2="272" y2="96"><stop offset="0" stop-color="${C.amber}"/><stop offset="0.5" stop-color="#FAB31A"/><stop offset="1" stop-color="${C.sunbeam}"/></linearGradient>`;
  if (mono) defs += `<mask id="${id}k" maskUnits="userSpaceOnUse" x="0" y="0" width="460" height="460"><rect width="460" height="460" fill="#fff"/><path d="${GLYPH}" fill="#000" stroke="#000" stroke-width="8" stroke-linejoin="round"/></mask>`;
  if (depth) defs += `<filter id="${id}s" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="3.2"/></filter>`;
  const body = `<path d="${FLAP}" fill="${flapFill}"${mono ? ` mask="url(#${id}k)"` : ''}/>`
    + (depth ? `<path d="${GLYPH}" fill="#000" opacity="0.6" filter="url(#${id}s)" transform="translate(1.5 3)"/>` : '')
    + `<path d="${GLYPH}" fill="${glyphFill}"/><circle cx="${SUN.cx}" cy="${SUN.cy}" r="${SUN.rr}" fill="${glyphFill}"/>`;
  return { defs, body };
}
const markSvg = (variant) => { const m = markParts('m', variant); return doc('0 0 512 512', `<defs>${m.defs}</defs><g transform="${place(256, 256, 440 / (BB.y2 - BB.y1))}">${m.body}</g>`); };

// ---------- app icon ----------
function appIcon(id, kind = 'standard') {
  const T = { standard: { x: 80, y: 80, s: 864, rx: 196 }, macos: { x: 100, y: 100, s: 824, rx: 185 }, small: { x: 0, y: 0, s: 1024, rx: 230 } }[kind];
  const small = kind === 'small';
  const k = (T.s * (small ? 0.66 : 0.585)) / GW;
  const cx = T.x + T.s / 2, cy = T.y + T.s / 2 - T.s * (small ? 0.004 : 0.016);
  const m = markParts(`${id}m`, 'dark', { depth: !small });
  const tile = `x="${T.x}" y="${T.y}" width="${T.s}" height="${T.s}" rx="${T.rx}"`;
  const defs = m.defs
    + `<linearGradient id="${id}t" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2C2829"/><stop offset="0.45" stop-color="#161416"/><stop offset="1" stop-color="#0E0C0D"/></linearGradient>`
    + `<radialGradient id="${id}h" cx="0.28" cy="0.02" r="0.8"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.09"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/></radialGradient>`
    + `<linearGradient id="${id}r" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.45"/><stop offset="0.3" stop-color="#FFFFFF" stop-opacity="0.1"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0.04"/></linearGradient>`
    + `<linearGradient id="${id}gl" x1="0" y1="0.2" x2="0.5" y2="0.6"><stop offset="0" stop-color="#F7A51C" stop-opacity="0.95"/><stop offset="0.5" stop-color="#F7A51C" stop-opacity="0"/></linearGradient>`
    + `<filter id="${id}b" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="22"/></filter>`
    + `<filter id="${id}d" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="${r(9 / k)}"/></filter>`;
  let body = '';
  if (!small) body += `<rect ${tile} fill="url(#${id}gl)" filter="url(#${id}b)" transform="translate(-14 -4)"/>`;
  body += `<rect ${tile} fill="url(#${id}t)"/>`;
  if (!small) body += `<rect ${tile} fill="url(#${id}h)"/><rect x="${T.x + 3}" y="${T.y + 3}" width="${T.s - 6}" height="${T.s - 6}" rx="${T.rx - 3}" fill="none" stroke="url(#${id}r)" stroke-width="6"/>`;
  const shadow = small ? '' : `<g filter="url(#${id}d)" opacity="0.7" transform="translate(${r(6 / k)} ${r(12 / k)})"><path d="${FLAP}" fill="#000"/><path d="${GLYPH}" fill="#000"/></g>`;
  body += `<g transform="${place(cx, cy, k)}">${shadow}${m.body}</g>`;
  const inner = `<defs>${defs}</defs>${body}`;
  return { inner, svg: doc('0 0 1024 1024', inner) };
}

// ---------- wordmark & lockups ----------
const WS = 200;
const wm = word(WS);
const capH = -shape(F[600], 'P', WS).bbox.y1;
const WW = wm.bbox.x2 - wm.bbox.x1;
const TAGLINE = 'Design. Arrange. Cherish.';
const tagFor = (wordWidth, size) => { // banner ratios: tagline 1.53× the wordmark width, cap height 0.468×
  const nat = shape(F[300], TAGLINE, size);
  const tr = (wordWidth * (240 / 157) - nat.advance) / (([...TAGLINE].length - 1) * size);
  return { tr, s: shape(F[300], TAGLINE, size, { tracking: tr }) };
};

function wordmarkPart(theme) {
  return { inner: `<path d="${wm.d}" fill="${theme === 'dark' ? '#FFFFFF' : C.charcoal}"/>`, box: box(wm.bbox, capH * 0.25) };
}
function lockupH(id, theme) {
  const m = markParts(`${id}m`, theme === 'dark' ? 'dark' : 'light');
  const mh = capH * 1.75, k = mh / (BB.y2 - BB.y1), mw = (BB.x2 - BB.x1) * k;
  const cy = -capH / 2, gap = capH * 0.45, wx = mw + gap - wm.bbox.x1;
  const inner = `<defs>${m.defs}</defs><g transform="${place(mw / 2, cy, k)}">${m.body}</g>`
    + `<path transform="translate(${r(wx)} 0)" d="${wm.d}" fill="${theme === 'dark' ? '#FFFFFF' : C.charcoal}"/>`;
  return { inner, box: box({ x1: 0, y1: Math.min(cy - mh / 2, wm.bbox.y1), x2: wx + wm.bbox.x2, y2: Math.max(cy + mh / 2, wm.bbox.y2) }, capH * 0.35) };
}
function lockupS(id, theme) {
  const dark = theme === 'dark';
  const m = markParts(`${id}m`, dark ? 'dark' : 'light');
  const k = (WW * 0.633) / GW, mh = (BB.y2 - BB.y1) * k;
  const mcy = -capH - capH * 0.88 - mh / 2;
  const t = tagFor(WW, WS * 0.468).s, tagBase = capH * 1.24;
  const half = Math.max(WW, t.advance) / 2;
  const inner = `<defs>${m.defs}</defs><g transform="${place(0, mcy, k)}">${m.body}</g>`
    + `<path transform="translate(${r(-WW / 2 - wm.bbox.x1)} 0)" d="${wm.d}" fill="${dark ? '#FFFFFF' : C.charcoal}"/>`
    + `<path transform="translate(${r(-t.advance / 2)} ${r(tagBase)})" d="${t.d}" fill="${dark ? C.mist : C.slate}"/>`;
  return { inner, box: box({ x1: -half, y1: mcy - mh / 2, x2: half, y2: tagBase + WS * 0.468 * 0.12 }, capH * 0.4) };
}

// ---------- splash (loading screen), 920 × 430 stage ----------
function splashHtml() {
  const sw = 157 / (WW / WS);                         // wordmark font size that gives the banner's 157 px width
  const ts = sw * 0.468, tr = tagFor(157, ts).tr;     // tagline size + tracking (em)
  const k = 0.41;                                     // logo scale (source px → stage px)
  const m = markParts('lg', 'dark', { depth: true });
  // wave crests traced from the original banner (stage px = source px − (0, 18))
  const LCA = 'M0 354C60 353 110 366 184 386C230 398 290 406 330 417';
  const LC = `${LCA}C370 428 410 431 470 432`;
  const RC = 'M560 431C640 428 700 414 780 393C830 380 880 374 920 373';
  const b64 = (w) => fs.readFileSync(fontFile(w, 'woff2')).toString('base64');
  const face = (w) => `@font-face{font-family:"Poppins";font-style:normal;font-weight:${w};font-display:block;src:url(data:font/woff2;base64,${b64(w)}) format("woff2")}`;
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>PixAlbum</title>
<!-- PixAlbum loading screen. Generated by brand/src/generate.mjs; edit the generator, not this file.
     App API: window.pixSplash.set(progress 0..1, "status text"). Preview: splash.html?progress=0.55&text=Preparing%20your%20workspace...
     Recommended window: 920 × 430 (or any 2.14:1 size), frameless, centered. Fonts: Poppins (OFL 1.1). -->
<style>
${face(300)}
${face(400)}
${face(600)}
html,body{margin:0;height:100%;background:#0F0E10;overflow:hidden;user-select:none;cursor:default}
svg{display:block;width:100%;height:100%}
.wm{font-family:Poppins,sans-serif;font-size:${r(sw)}px;font-weight:400;fill:#FFFFFF}
.wm .b{font-weight:600}
.tag{font-family:Poppins,sans-serif;font-size:${r(ts)}px;font-weight:300;letter-spacing:${r(tr * ts)}px;fill:${C.mist}}
.st{font-family:Poppins,sans-serif;font-size:12.6px;font-weight:400;fill:${C.mist}}
</style>
</head>
<body>
<svg viewBox="0 0 920 430" preserveAspectRatio="xMidYMid slice" role="img" aria-label="PixAlbum is loading">
<defs>
<radialGradient id="bg" cx="0.5" cy="0.4" r="0.75"><stop offset="0" stop-color="#1C1B1F"/><stop offset="0.6" stop-color="#151417"/><stop offset="1" stop-color="#0E0D10"/></radialGradient>
<radialGradient id="disc" cx="0.5" cy="0.25" r="0.85"><stop offset="0" stop-color="#1F1E22"/><stop offset="1" stop-color="#161518"/></radialGradient>
<linearGradient id="barFill" x1="0" x2="1"><stop offset="0" stop-color="#F4AE1F"/><stop offset="1" stop-color="#FFC845"/></linearGradient>
<linearGradient id="rim" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.22"/><stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0.05"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0.01"/></linearGradient>
<linearGradient id="wlBand" x1="0" x2="1"><stop offset="0" stop-color="#F6A932"/><stop offset="0.55" stop-color="#E3952F"/><stop offset="1" stop-color="#C27726"/></linearGradient>
<linearGradient id="wlBody" gradientUnits="userSpaceOnUse" x1="0" y1="372" x2="0" y2="430"><stop offset="0" stop-color="#94592A"/><stop offset="1" stop-color="#3C2819"/></linearGradient>
<linearGradient id="wlShade" x1="0" x2="1"><stop offset="0" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="0.35"/></linearGradient>
<linearGradient id="wr" x1="0" x2="1"><stop offset="0" stop-color="#F3AC34"/><stop offset="0.45" stop-color="#EEA236"/><stop offset="0.75" stop-color="#E09232"/><stop offset="1" stop-color="#C47F30"/></linearGradient>
<linearGradient id="wrShade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="0.12"/></linearGradient>
<filter id="soft" x="-10%" y="-50%" width="120%" height="200%"><feGaussianBlur stdDeviation="7"/></filter>
<filter id="glow" x="-10%" y="-300%" width="120%" height="700%"><feGaussianBlur stdDeviation="3"/></filter>
<filter id="lift" x="-30%" y="-30%" width="160%" height="160%"><feDropShadow dx="0" dy="5" stdDeviation="6" flood-color="#000" flood-opacity="0.6"/></filter>
${m.defs}
</defs>
<rect width="920" height="430" fill="url(#bg)"/>
<circle cx="461" cy="175" r="186" fill="none" stroke="#FFFFFF" stroke-opacity="0.045"/>
<circle cx="461" cy="175" r="141" fill="none" stroke="#FFFFFF" stroke-opacity="0.05"/>
<circle cx="461" cy="175" r="104" fill="url(#disc)" stroke="url(#rim)" stroke-width="1.2"/>
<path d="${LC}" fill="none" stroke="#F5A623" stroke-width="16" stroke-opacity="0.28" filter="url(#soft)"/>
<path d="${LC}L470 432L0 432Z" fill="url(#wlBody)"/>
<path d="${LC}L470 432L0 432Z" fill="url(#wlShade)"/>
<path d="M330 432C420 425 520 420 640 428L640 432Z" fill="#3A2819" opacity="0.8"/>
<path d="${LCA}L330 418C280 410 240 401 200 394C160 387 140 382 115 380C80 376 40 374 0 378Z" fill="url(#wlBand)"/>
<path d="${LC}" fill="none" stroke="#FFC24F" stroke-width="1.8" stroke-opacity="0.9"/>
<path d="${RC}" fill="none" stroke="#F5A623" stroke-width="22" stroke-opacity="0.3" filter="url(#soft)"/>
<path d="${RC}L920 432L560 432Z" fill="url(#wr)"/>
<path d="${RC}L920 432L560 432Z" fill="url(#wrShade)"/>
<path d="${RC}" fill="none" stroke="#FFCF66" stroke-width="1.6" stroke-opacity="0.85"/>
<g filter="url(#lift)" transform="${place(461.5, 162.5, k)}">${m.body}</g>
<text class="wm" x="460" y="259" text-anchor="middle"><tspan class="b">Pix</tspan>Album</text>
<text class="tag" x="460" y="290" text-anchor="middle">${TAGLINE}</text>
<rect x="319" y="337" width="282" height="6" rx="3" fill="${C.graphite}"/>
<rect id="barGlow" x="319" y="337" width="0" height="6" rx="3" fill="#F8B929" opacity="0.45" filter="url(#glow)"/>
<rect id="bar" x="319" y="337" width="0" height="6" rx="3" fill="url(#barFill)"/>
<text id="status" class="st" x="460" y="373" text-anchor="middle">Preparing your workspace...</text>
</svg>
<script>
(function () {
  var W = 282, bar = document.getElementById('bar'), glow = document.getElementById('barGlow'), st = document.getElementById('status');
  var cur = 0, anim = 0, still = window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
  function draw(p) { var w = (W * p).toFixed(1); bar.setAttribute('width', w); glow.setAttribute('width', w); }
  function set(p, text) {
    p = Math.max(0, Math.min(1, Number(p) || 0));
    if (text) st.textContent = text;
    cancelAnimationFrame(anim);
    if (still) { cur = p; draw(p); return; }
    var from = cur, t0 = performance.now();
    (function step(t) { var k = Math.min(1, (t - t0) / 400); cur = from + (p - from) * (1 - Math.pow(1 - k, 3)); draw(cur); if (k < 1) anim = requestAnimationFrame(step); })(t0);
  }
  var creep = 0; // inside the app: creep forward until the app reports real progress
  window.pixSplash = { set: function (p, text) { clearInterval(creep); set(p, text); } };
  var q = new URLSearchParams(location.search);
  if (q.has('progress')) { still = true; set(q.get('progress'), q.get('text')); return; }
  if (window.__TAURI_INTERNALS__) { set(0.1); creep = setInterval(function () { set(cur + (0.85 - cur) * 0.2); }, 450); return; }
  var steps = [[0.18, 'Preparing your workspace...'], [0.42, 'Loading templates...'], [0.68, 'Warming up AI models...'], [0.9, 'Opening your library...'], [1, 'Ready']], i = 0;
  set(0.04, steps[0][1]);
  var timer = setInterval(function () { var s = steps[i++]; if (!s) { clearInterval(timer); return; } set(s[0], s[1]); }, 900);
})();
</script>
</body>
</html>
`;
}

// ---------- output helpers ----------
const write = (rel, data) => { const p = path.join(outDir, rel); fs.mkdirSync(path.dirname(p), { recursive: true }); fs.writeFileSync(p, data); };
const png = (svg, width) => new Resvg(svg, { fitTo: { mode: 'width', value: width }, font: { loadSystemFonts: false } }).render().asPng();
function ico(entries) {
  const head = Buffer.alloc(6); head.writeUInt16LE(1, 2); head.writeUInt16LE(entries.length, 4);
  const dir = Buffer.alloc(16 * entries.length); let off = 6 + 16 * entries.length;
  entries.forEach((e, i) => {
    const o = i * 16, s = e.size >= 256 ? 0 : e.size;
    dir.writeUInt8(s, o); dir.writeUInt8(s, o + 1); dir.writeUInt16LE(1, o + 4); dir.writeUInt16LE(32, o + 6);
    dir.writeUInt32LE(e.buf.length, o + 8); dir.writeUInt32LE(off, o + 12); off += e.buf.length;
  });
  return Buffer.concat([head, dir, ...entries.map((e) => e.buf)]);
}
const dataUri = (rel) => { const p = path.join(outDir, rel); return fs.existsSync(p) ? `data:image/png;base64,${fs.readFileSync(p).toString('base64')}` : null; };

// ---------- generate files ----------
const names = { dark: 'mark-on-dark', light: 'mark-on-light', monoInk: 'mark-mono-ink', monoWhite: 'mark-mono-white' };
for (const v of Object.keys(names)) write(`logo/${names[v]}.svg`, markSvg(v));
for (const t of ['light', 'dark']) {
  const w = wordmarkPart(t), h = lockupH(`h${t}`, t), s = lockupS(`s${t}`, t);
  write(`logo/wordmark-on-${t}.svg`, doc(vb(w.box), w.inner));
  write(`logo/lockup-horizontal-on-${t}.svg`, doc(vb(h.box), h.inner));
  write(`logo/lockup-stacked-on-${t}.svg`, doc(vb(s.box), s.inner));
  write(`logo/png/lockup-horizontal-on-${t}.png`, png(doc(vb(h.box), h.inner), 1600));
  write(`logo/png/lockup-stacked-on-${t}.png`, png(doc(vb(s.box), s.inner), 1200));
}
const icon = appIcon('a'), iconSmall = appIcon('b', 'small'), iconMac = appIcon('c', 'macos');
write('icon/app-icon.svg', icon.svg); write('icon/app-icon-small.svg', iconSmall.svg); write('icon/app-icon-macos.svg', iconMac.svg);
const pngs = {};
for (const s of [16, 24, 32, 48, 64, 128, 256, 512, 1024]) { pngs[s] = png(s <= 48 ? iconSmall.svg : icon.svg, s); write(`icon/app-icon-${s}.png`, pngs[s]); }
write('icon/app-icon-macos-1024.png', png(iconMac.svg, 1024));
write('icon/app.ico', ico([16, 24, 32, 48, 64, 128, 256].map((s) => ({ size: s, buf: pngs[s] }))));
write('splash/splash.html', splashHtml());
for (const w of [300, 400, 600]) write(`fonts/poppins-latin-${w}-normal.woff2`, fs.readFileSync(fontFile(w, 'woff2')));
write('fonts/OFL-Poppins.txt', fs.readFileSync(path.join(toolsDir, 'node_modules', '@fontsource', 'poppins', 'LICENSE')));

// ---------- brand board ----------
const BW = 1600, BH = 1290;
const nest = (x, y, w, h, part) => `<svg x="${x}" y="${y}" width="${w}" height="${h}" viewBox="${vb(part.box)}">${part.inner}</svg>`;
const img = (uri, x, y, w, h) => uri ? `<image href="${uri}" x="${x}" y="${y}" width="${w}" height="${h}" preserveAspectRatio="xMidYMid meet"/>` : `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="#DDD"/>`;
let bd = `<rect width="${BW}" height="${BH}" fill="#F4F2EF"/>`;
bd += label('PixAlbum', 64, 84, 34, C.charcoal, 600) + label('Brand board · v2 (owner logo, vector redraw) · 23 Dec 2026', 1536, 84, 19, C.slate, 400, 'end');
// originals vs redraw
bd += `<rect x="64" y="116" width="1472" height="682" rx="24" fill="#FFFFFF"/>`;
bd += label('Your original', 96, 158, 17, C.slate, 600) + label('Vector redraw', 96, 488, 17, C.slate, 600);
bd += img(dataUri('source/app-icon-original.png'), 96, 176, 260, 257);
bd += `<svg x="96" y="506" width="260" height="260" viewBox="0 0 1024 1024">${appIcon('bi').inner}</svg>`;
bd += img(dataUri('source/loading-banner-original.png'), 400, 176, 600, 290);
bd += img(dataUri('splash/splash-preview.png'), 400, 506, 600, 280);
bd += `<rect x="1040" y="176" width="464" height="290" rx="16" fill="#F4F2EF"/>` + nest(1070, 196, 404, 250, lockupS('bs1', 'light'));
bd += `<rect x="1040" y="506" width="464" height="280" rx="16" fill="${C.charcoal}"/>` + nest(1070, 526, 404, 240, lockupS('bs2', 'dark'));
// horizontal lockups
bd += `<rect x="64" y="822" width="560" height="150" rx="20" fill="#FFFFFF"/>` + nest(104, 852, 480, 90, lockupH('bh1', 'light'));
bd += `<rect x="64" y="988" width="560" height="150" rx="20" fill="${C.charcoal}"/>` + nest(104, 1018, 480, 90, lockupH('bh2', 'dark'));
// icon sizes at 1:1
let x = 660; const base = 960;
for (const s of [16, 24, 32, 48, 64, 128]) {
  bd += `<image href="data:image/png;base64,${pngs[s].toString('base64')}" x="${x}" y="${base - s}" width="${s}" height="${s}"/>`;
  bd += label(`${s}`, x + s / 2, base + 22, 13, C.slate, 400, 'middle'); x += s + 22;
}
bd += label('Actual pixel sizes (16–48 px use the simplified icon)', 660, base + 48, 13, C.slate);
// mark variants
[['dark', C.charcoal], ['light', '#FFFFFF'], ['monoInk', '#FFFFFF'], ['monoWhite', C.charcoal]].forEach(([v, bg], i) => {
  const tx = 1090 + i * 112, ty = 836, m = markParts(`bv${i}`, v);
  bd += `<rect x="${tx}" y="${ty}" width="96" height="96" rx="14" fill="${bg}"${bg === '#FFFFFF' ? ' stroke="#E3DED8" stroke-width="1.5"' : ''}/>`;
  bd += `<svg x="${tx + 8}" y="${ty + 8}" width="80" height="80" viewBox="0 0 512 512"><defs>${m.defs}</defs><g transform="${place(256, 256, 440 / (BB.y2 - BB.y1))}">${m.body}</g></svg>`;
  bd += label({ dark: 'On dark', light: 'On light', monoInk: 'Mono ink', monoWhite: 'Mono white' }[v], tx + 48, ty + 120, 13, C.slate, 400, 'middle');
});
// palette
[['Charcoal', C.charcoal], ['Graphite', C.graphite], ['Warm White', C.white], ['Gold', C.gold], ['Amber', C.amber], ['Sunbeam', C.sunbeam], ['Ember', C.ember], ['Mist', C.mist]].forEach(([n, hex], i) => {
  const sx = 660 + i * 110, sy = 1030;
  bd += `<rect x="${sx}" y="${sy}" width="98" height="70" rx="12" fill="${hex}"${['Warm White', 'Mist'].includes(n) ? ' stroke="#DAD4CC" stroke-width="1.5"' : ''}/>`;
  bd += label(n, sx, sy + 92, 13, C.charcoal, 600) + label(hex, sx, sy + 110, 12, C.slate);
});
write('preview.png', png(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${BW} ${BH}" width="${BW}" height="${BH}">${bd}</svg>`, BW));
console.log(JSON.stringify({ capH: r(capH), wordmarkWidth: r(WW), splashWordSize: r(157 / (WW / WS)) }));
