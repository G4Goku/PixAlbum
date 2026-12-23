// Generates PixAlbum brand assets: SVG masters, PNG exports, ICO, brand board.
// usage: node brand.mjs <toolsDir> <outDir>
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';

const [, , toolsDir, outDir] = process.argv;
if (!toolsDir || !outDir) { console.error('usage: node brand.mjs <toolsDir> <outDir>'); process.exit(1); }
const require = createRequire(path.join(toolsDir, 'package.json'));
const opentype = require('opentype.js');
const { Resvg } = require('@resvg/resvg-js');

const fontPath = (pkg, file) => path.join(toolsDir, 'node_modules', '@fontsource', pkg, 'files', file);
function loadFont(p) {
  const b = fs.readFileSync(p);
  return opentype.parse(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength));
}
const F = {
  display: loadFont(fontPath('fraunces', 'fraunces-latin-600-normal.woff')),
  ui400: loadFont(fontPath('inter', 'inter-latin-400-normal.woff')),
  ui500: loadFont(fontPath('inter', 'inter-latin-500-normal.woff')),
  ui600: loadFont(fontPath('inter', 'inter-latin-600-normal.woff')),
};

export const C = {
  ink: '#15121C', inkSoft: '#5A5168',
  paper: '#F6F1E9', paperShade: '#CDBB9E', paper2: '#ECE3D5',
  gold: '#F5C063', ember: '#EC8756', rose: '#E0585A',
  mute: '#857E91', muteDark: '#A79FB3',
  g900: '#1E1E1E', g800: '#2A2A2A', g700: '#3A3A3A',
};
const r = (n) => Math.round(n * 100) / 100;

// ---------- text → outlines ----------
function shape(font, text, size, tracking = 0) {
  const glyphs = font.stringToGlyphs(text);
  const scale = size / font.unitsPerEm;
  let x = 0; const parts = [];
  let x1 = Infinity, y1 = Infinity, x2 = -Infinity, y2 = -Infinity;
  glyphs.forEach((g, i) => {
    const p = g.getPath(x, 0, size);
    const bb = p.getBoundingBox();
    if (bb.x2 > bb.x1) { x1 = Math.min(x1, bb.x1); y1 = Math.min(y1, bb.y1); x2 = Math.max(x2, bb.x2); y2 = Math.max(y2, bb.y2); }
    parts.push(p.toPathData(2));
    let adv = g.advanceWidth * scale;
    if (i < glyphs.length - 1) adv += font.getKerningValue(g, glyphs[i + 1]) * scale;
    x += adv + tracking * size;
  });
  return { d: parts.join(''), advance: x - tracking * size, bbox: { x1, y1, x2, y2 } };
}
function label(text, x, y, size, color, font = F.ui400, anchor = 'start', tracking = 0) {
  const s = shape(font, text, size, tracking);
  const dx = anchor === 'middle' ? -s.advance / 2 : anchor === 'end' ? -s.advance : 0;
  return `<path transform="translate(${r(x + dx)} ${r(y)})" d="${s.d}" fill="${color}"/>`;
}

// ---------- the mark: sun rising from an open album (512 grid) ----------
const page = (side, t) => side === 'L'
  ? `M250 318C232 290 160 262 64 262L64 ${262 + t}C160 ${262 + t} 232 ${290 + t} 250 ${318 + t}Z`
  : `M262 318C280 290 352 262 448 262L448 ${262 + t}C352 ${262 + t} 280 ${290 + t} 262 ${318 + t}Z`;
const horizon = (l) => `M0 0H512V${262 - l}H448C352 ${262 - l} 280 ${290 - l} 262 ${318 - l}H250C232 ${290 - l} 160 ${262 - l} 64 ${262 - l}H0Z`;

const MARK = {
  dark: { pages: C.paper, stack: C.paperShade, sun: 'grad' },
  light: { pages: C.ink, stack: C.inkSoft, sun: 'grad' },
  monoInk: { pages: C.ink, stack: null, sun: C.ink },
  monoWhite: { pages: '#FFFFFF', stack: null, sun: '#FFFFFF' },
};
// content box in the 512 grid (normal variant): x 64..448, y 88..424
const MB = { x: 64, y: 88, w: 384, h: 336 };

// Aperture blades inside the sun: 6 lines, each from a hexagon vertex through the next vertex to the rim.
function aperture(cx, cy, R, ri, a0) {
  const V = [...Array(6)].map((_, k) => { const a = a0 + (k * Math.PI) / 3; return [cx + ri * Math.cos(a), cy + ri * Math.sin(a)]; });
  return V.map((p, k) => {
    const q = V[(k + 1) % 6];
    const len = Math.hypot(q[0] - p[0], q[1] - p[1]);
    const d = [(q[0] - p[0]) / len, (q[1] - p[1]) / len];
    const b = d[0] * (p[0] - cx) + d[1] * (p[1] - cy);
    const t = -b + Math.sqrt(b * b - ri * ri + R * R);
    return `M${r(p[0])} ${r(p[1])}L${r(p[0] + t * d[0])} ${r(p[1] + t * d[1])}`;
  }).join('');
}

function mark(id, variant, { simple = false } = {}) {
  const v = MARK[variant];
  const t = simple ? 120 : 100;
  const lift = simple ? 26 : 14;
  const stackOn = Boolean(v.stack) && !simple;
  const irisOn = v.sun === 'grad' && !simple;
  const bottom = 318 + t + (stackOn ? 22 : 0);
  const ty = r(256 - (104 + bottom) / 2);
  const sunFill = v.sun === 'grad' ? `url(#${id}-sun)` : v.sun;
  const defs = `<linearGradient id="${id}-sun" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${C.gold}"/><stop offset="0.5" stop-color="${C.ember}"/><stop offset="0.85" stop-color="${C.rose}"/></linearGradient>`
    + `<clipPath id="${id}-hz"><path d="${horizon(lift)}"/></clipPath>`
    + `<clipPath id="${id}-disc"><circle cx="256" cy="226" r="122"/></clipPath>`;
  const iris = irisOn
    ? `<path d="${aperture(256, 226, 122, 50, -Math.PI / 2)}" fill="none" stroke="#9E3346" stroke-opacity="0.32" stroke-width="5" clip-path="url(#${id}-disc)"/>`
    : '';
  const stack = stackOn
    ? `<path d="${page('L', t)}" transform="translate(0 22)" fill="${v.stack}"/><path d="${page('R', t)}" transform="translate(0 22)" fill="${v.stack}"/>`
    : '';
  const body = `<g transform="translate(0 ${ty})"><g clip-path="url(#${id}-hz)"><circle cx="256" cy="226" r="122" fill="${sunFill}"/>${iris}</g>${stack}`
    + `<path d="${page('L', t)}" fill="${v.pages}"/><path d="${page('R', t)}" fill="${v.pages}"/></g>`;
  return { defs, body };
}

const doc = (vb, inner) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}">${inner}</svg>`;
const markSvg = (variant) => { const m = mark('m', variant); return doc('0 0 512 512', `<defs>${m.defs}</defs>${m.body}`); };

// ---------- app icon ----------
function appIcon(id, { simple = false, macos = false } = {}) {
  const m = mark(`${id}m`, 'dark', { simple });
  const tile = macos ? { x: 100, y: 100, s: 824, rx: 185 } : { x: 0, y: 0, s: 1024, rx: 228 };
  const k = simple ? 1.9 : 1.62;
  const ms = (tile.s / 1024) * k;
  const ox = tile.x + (tile.s - 512 * ms) / 2;
  const oy = tile.y + (tile.s - 512 * ms) / 2;
  const defs = `<linearGradient id="${id}bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2B2236"/><stop offset="1" stop-color="#110E16"/></linearGradient>`
    + `<radialGradient id="${id}gl" cx="0.5" cy="0.4" r="0.5"><stop offset="0" stop-color="${C.ember}" stop-opacity="${simple ? 0 : 0.26}"/><stop offset="1" stop-color="${C.ember}" stop-opacity="0"/></radialGradient>`
    + m.defs;
  const rect = (fill) => `<rect x="${tile.x}" y="${tile.y}" width="${tile.s}" height="${tile.s}" rx="${tile.rx}" fill="${fill}"/>`;
  const border = simple ? '' : `<rect x="${tile.x + 6}" y="${tile.y + 6}" width="${tile.s - 12}" height="${tile.s - 12}" rx="${tile.rx - 6}" fill="none" stroke="#FFFFFF" stroke-opacity="0.09" stroke-width="12"/>`;
  const inner = `<defs>${defs}</defs>${rect(`url(#${id}bg)`)}${rect(`url(#${id}gl)`)}${border}<g transform="translate(${r(ox)} ${r(oy)}) scale(${r(ms)})">${m.body}</g>`;
  return { inner, svg: doc('0 0 1024 1024', inner) };
}

// ---------- wordmark & lockups ----------
const WM = 200;
const wm = shape(F.display, 'PixAlbum', WM, -0.004);
const capH = -shape(F.display, 'P', WM).bbox.y1;
const TAG = 'EVERY STORY, PRINT-PERFECT';

function box(x1, y1, x2, y2, pad) { return { x: x1 - pad, y: y1 - pad, w: x2 - x1 + 2 * pad, h: y2 - y1 + 2 * pad }; }
const vbStr = (b) => `${r(b.x)} ${r(b.y)} ${r(b.w)} ${r(b.h)}`;

function wordmark(theme) {
  const color = theme === 'dark' ? C.paper : C.ink;
  const b = box(wm.bbox.x1, wm.bbox.y1, wm.bbox.x2, wm.bbox.y2, capH * 0.25);
  const inner = `<path d="${wm.d}" fill="${color}"/>`;
  return { inner, box: b, svg: doc(vbStr(b), inner) };
}

function lockupH(id, theme) {
  const dark = theme === 'dark';
  const m = mark(`${id}m`, dark ? 'dark' : 'light');
  const markH = capH * 1.9, ms = markH / MB.h, markW = MB.w * ms;
  const top = -capH / 2 - markH / 2;
  const gap = capH * 0.42;
  const wx = markW + gap - wm.bbox.x1;
  const b = box(0, Math.min(top, wm.bbox.y1), wx + wm.bbox.x2, Math.max(top + markH, wm.bbox.y2), capH * 0.35);
  const inner = `<defs>${m.defs}</defs><g transform="translate(${r(-MB.x * ms)} ${r(top - MB.y * ms)}) scale(${r(ms)})">${m.body}</g>`
    + `<path transform="translate(${r(wx)} 0)" d="${wm.d}" fill="${dark ? C.paper : C.ink}"/>`;
  return { inner, box: b, svg: doc(vbStr(b), inner) };
}

function lockupS(id, theme) {
  const dark = theme === 'dark';
  const m = mark(`${id}m`, dark ? 'dark' : 'light');
  const markH = capH * 2.5, ms = markH / MB.h, markW = MB.w * ms;
  const wmW = wm.bbox.x2 - wm.bbox.x1;
  const baseline = markH + capH * 0.6 + capH;
  const tagSize = capH * 0.25;
  const tag = shape(F.ui500, TAG, tagSize, 0.22);
  const tagBase = baseline + capH * 0.5 + tagSize * 0.73;
  const half = Math.max(wmW, tag.advance, markW) / 2;
  const b = box(-half, 0, half, tagBase + tagSize * 0.1, capH * 0.35);
  const inner = `<defs>${m.defs}</defs><g transform="translate(${r(-markW / 2 - MB.x * ms)} ${r(-MB.y * ms)}) scale(${r(ms)})">${m.body}</g>`
    + `<path transform="translate(${r(-wmW / 2 - wm.bbox.x1)} ${r(baseline)})" d="${wm.d}" fill="${dark ? C.paper : C.ink}"/>`
    + `<path transform="translate(${r(-tag.advance / 2)} ${r(tagBase)})" d="${tag.d}" fill="${dark ? C.muteDark : C.mute}"/>`;
  return { inner, box: b, svg: doc(vbStr(b), inner) };
}

// ---------- output helpers ----------
const write = (rel, data) => { const p = path.join(outDir, rel); fs.mkdirSync(path.dirname(p), { recursive: true }); fs.writeFileSync(p, data); };
const png = (svg, width) => new Resvg(svg, { fitTo: { mode: 'width', value: width }, font: { loadSystemFonts: false } }).render().asPng();
function ico(entries) {
  const head = Buffer.alloc(6); head.writeUInt16LE(0, 0); head.writeUInt16LE(1, 2); head.writeUInt16LE(entries.length, 4);
  const dir = Buffer.alloc(16 * entries.length); let off = 6 + 16 * entries.length;
  entries.forEach((e, i) => {
    const o = i * 16, s = e.size >= 256 ? 0 : e.size;
    dir.writeUInt8(s, o); dir.writeUInt8(s, o + 1); dir.writeUInt16LE(1, o + 4); dir.writeUInt16LE(32, o + 6);
    dir.writeUInt32LE(e.buf.length, o + 8); dir.writeUInt32LE(off, o + 12); off += e.buf.length;
  });
  return Buffer.concat([head, dir, ...entries.map((e) => e.buf)]);
}

// ---------- generate ----------
for (const v of ['dark', 'light', 'monoInk', 'monoWhite']) {
  const name = { dark: 'mark-on-dark', light: 'mark-on-light', monoInk: 'mark-mono-ink', monoWhite: 'mark-mono-white' }[v];
  write(`logo/${name}.svg`, markSvg(v));
}
for (const t of ['light', 'dark']) {
  write(`logo/wordmark-on-${t}.svg`, wordmark(t).svg);
  const h = lockupH(`h${t}`, t), s = lockupS(`s${t}`, t);
  write(`logo/lockup-horizontal-on-${t}.svg`, h.svg);
  write(`logo/lockup-stacked-on-${t}.svg`, s.svg);
  write(`logo/png/lockup-horizontal-on-${t}.png`, png(h.svg, 1600));
  write(`logo/png/lockup-stacked-on-${t}.png`, png(s.svg, 1200));
}

const icon = appIcon('a');
const iconSmall = appIcon('b', { simple: true });
const iconMac = appIcon('c', { macos: true });
write('icon/app-icon.svg', icon.svg);
write('icon/app-icon-small.svg', iconSmall.svg);
write('icon/app-icon-macos.svg', iconMac.svg);
const sizes = [16, 24, 32, 48, 64, 128, 256, 512, 1024];
const pngs = {};
for (const s of sizes) {
  pngs[s] = png(s <= 48 ? iconSmall.svg : icon.svg, s);
  write(`icon/app-icon-${s}.png`, pngs[s]);
}
write('icon/app-icon-macos-1024.png', png(iconMac.svg, 1024));
write('icon/app.ico', ico([16, 24, 32, 48, 64, 128, 256].map((s) => ({ size: s, buf: pngs[s] }))));

// ---------- brand board ----------
const W = 1600, H = 1140;
const nest = (x, y, w, h, part) => `<svg x="${x}" y="${y}" width="${w}" height="${h}" viewBox="${vbStr(part.box)}">${part.inner}</svg>`;
let board = `<rect width="${W}" height="${H}" fill="${C.paper}"/>`;
board += label('PixAlbum', 64, 86, 34, C.ink, F.ui600) + label('Brand board · v1 · 23 Dec 2026', 1536, 86, 20, C.mute, F.ui400, 'end');
board += `<rect x="64" y="124" width="920" height="320" rx="24" fill="#FFFFFF"/>` + nest(134, 184, 780, 200, lockupH('bh', 'light'));
board += `<rect x="64" y="468" width="920" height="430" rx="24" fill="${C.ink}"/>` + nest(224, 512, 600, 342, lockupS('bs', 'dark'));
board += label('Horizontal lockup', 88, 424, 15, C.mute);
board += label('Stacked lockup + tagline', 88, 878, 15, C.muteDark);
// app icon
board += `<svg x="1024" y="124" width="300" height="300" viewBox="0 0 1024 1024">${appIcon('bi').inner}</svg>`;
board += `<svg x="1356" y="244" width="180" height="180" viewBox="0 0 1024 1024">${appIcon('bm', { macos: true }).inner}</svg>`;
board += label('App icon', 1024, 452, 15, C.mute) + label('macOS tile', 1356, 452, 15, C.mute);
// small sizes at 1:1
let x = 1024; const base = 610;
for (const s of [16, 24, 32, 48, 64, 128]) {
  board += `<image href="data:image/png;base64,${pngs[s].toString('base64')}" x="${x}" y="${base - s}" width="${s}" height="${s}"/>`;
  board += label(`${s}`, x + s / 2, base + 24, 13, C.mute, F.ui400, 'middle');
  x += s + 26;
}
board += label('Actual pixel sizes (16–48 use the simplified icon)', 1024, base + 52, 13, C.mute);
// mark variants
const tiles = [['dark', C.ink], ['light', C.paper2], ['monoInk', '#FFFFFF'], ['monoWhite', C.ink]];
tiles.forEach(([v, bg], i) => {
  const tx = 1024 + i * 133, ty = 700;
  const m = mark(`bv${i}`, v);
  board += `<rect x="${tx}" y="${ty}" width="112" height="112" rx="16" fill="${bg}"${bg === '#FFFFFF' ? ' stroke="#E2D9CB" stroke-width="1.5"' : ''}/>`;
  board += `<svg x="${tx + 10}" y="${ty + 10}" width="92" height="92" viewBox="0 0 512 512"><defs>${m.defs}</defs>${m.body}</svg>`;
  board += label({ dark: 'On dark', light: 'On light', monoInk: 'Mono ink', monoWhite: 'Mono white' }[v], tx + 56, ty + 136, 13, C.mute, F.ui400, 'middle');
});
// palette
const swatches = [['Ink', C.ink], ['Paper', C.paper], ['Gold', C.gold], ['Ember', C.ember], ['Rose', C.rose], ['Grey 900', C.g900], ['Grey 800', C.g800], ['Grey 700', C.g700]];
swatches.forEach(([n, hex], i) => {
  const sx = 64 + i * 184, sy = 966;
  board += `<rect x="${sx}" y="${sy}" width="170" height="88" rx="14" fill="${hex}"${n === 'Paper' ? ' stroke="#D8CFC0" stroke-width="1.5"' : ''}/>`;
  board += label(n, sx, sy + 114, 15, C.ink, F.ui600) + label(hex, sx + 170, sy + 114, 14, C.mute, F.ui400, 'end');
});
board += label('Palette', 64, 948, 15, C.mute);
const boardSvg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}">${board}</svg>`;
write('preview.png', png(boardSvg, W));
console.log(JSON.stringify({ capH: r(capH), wordmarkWidth: r(wm.bbox.x2 - wm.bbox.x1), files: 'ok' }));
