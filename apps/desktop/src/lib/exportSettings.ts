import type {
  Album_Serialize as Album,
  ExportSettings,
  FileKind,
  Issue_Serialize as Issue,
  Preset_Serialize as Preset,
  ProfileChoice,
  Split,
  ToneShift,
} from "@pixalbum/bindings";

// Export settings as the Export page shows them. File names mirror `album-export`'s naming.rs
// and pixel sizes its `spread_pixels` and page split, so what the page says is what gets written.

const RESERVED = /^(CON|PRN|AUX|NUL)$|^(COM|LPT)[0-9]$/i;

/** A name any file system takes: no reserved characters, trailing dots or device names. */
export function safeName(name: string): string {
  let s = Array.from(name, (c) => {
    const code = c.codePointAt(0) ?? 0;
    const control = code < 0x20 || (code >= 0x7f && code <= 0x9f);
    return control || '<>:"/\\|?*'.includes(c) ? "_" : c;
  }).join("");
  s = s.trim().replace(/[. ]+$/, "");
  if (Array.from(s).length > 120) {
    s = Array.from(s)
      .slice(0, 120)
      .join("")
      .replace(/[. ]+$/, "");
  }
  if (s === "") return "album";
  return RESERVED.test(s.split(".")[0] ?? "") ? `_${s}` : s;
}

const pad = (n: number, width: number) => String(n).padStart(width, "0");

/** A file name without extension: `{album}`, `{spread}` and `{page}`, each with an optional width. */
export function fileStem(pattern: string, album: string, spread: number, page: number | null) {
  let out = "";
  let rest = pattern;
  let hadPage = false;
  for (;;) {
    const start = rest.indexOf("{");
    if (start < 0) break;
    out += rest.slice(0, start);
    const len = rest.slice(start).indexOf("}");
    if (len < 0) {
      out += rest.slice(start);
      rest = "";
      break;
    }
    const token = rest.slice(start + 1, start + len);
    const colon = token.indexOf(":");
    const name = colon < 0 ? token : token.slice(0, colon);
    const widthText = colon < 0 ? "" : token.slice(colon + 1);
    const width = /^\+?\d+$/.test(widthText) ? Number(widthText) : 0;
    let value: string | null = null;
    if (name === "album") value = album;
    else if (name === "spread") value = pad(spread, width);
    else if (name === "page") {
      hadPage = true;
      value = page === null ? "" : pad(page, width);
    }
    out += value ?? rest.slice(start, start + len + 1);
    rest = rest.slice(start + len + 1);
  }
  out += rest;
  if (page !== null && !hadPage) out += `_${pad(page, 2)}`;
  return safeName(out);
}

const EXTENSIONS: Record<FileKind["kind"], string> = {
  jpeg: "jpg",
  tiff: "tif",
  png: "png",
  pdf: "pdf",
};

export function extension(format: FileKind): string {
  return EXTENSIONS[format.kind];
}

/** The first and last file names of an export of spreads `numbers` (from 1); a PDF export is one file. */
export function sampleNames(
  settings: ExportSettings,
  album: string,
  pagesPerSpread: number,
  numbers: readonly number[],
): { first: string; last: string } | null {
  const firstSpread = numbers[0];
  const lastSpread = numbers[numbers.length - 1];
  if (firstSpread === undefined || lastSpread === undefined) return null;
  if (settings.format.kind === "pdf") {
    const pdf = `${safeName(album)}.pdf`;
    return { first: pdf, last: pdf };
  }
  const pages = settings.split === "pages";
  const ext = extension(settings.format);
  const name = (spread: number, page: number) =>
    `${fileStem(settings.naming, album, spread, pages ? page : null)}.${ext}`;
  const perSpread = pages ? pagesPerSpread : 1;
  return {
    first: name(firstSpread, (firstSpread - 1) * perSpread + 1),
    last: name(lastSpread, lastSpread * perSpread),
  };
}

/** The pixel size of each file: the spread with bleed, or one page (both are the same width) when split at the fold. */
export function filePixels(preset: Preset, dpi: number, split: Split) {
  const perMm = Math.fround(Math.fround(dpi) / Math.fround(25.4));
  const bleed = preset.bleedMm ?? 0;
  const pageW = preset.page.w ?? 0;
  const w = pageW * preset.pagesPerSpread + 2 * bleed;
  const h = (preset.page.h ?? 0) + 2 * bleed;
  const width = Math.round(Math.fround(Math.fround(w) * perMm));
  const height = Math.round(Math.fround(Math.fround(h) * perMm));
  if (split === "pages" && preset.pagesPerSpread === 2) {
    return { width: Math.min(Math.round((pageW + bleed) * perMm), width), height };
  }
  return { width, height };
}

/** The cover's file, as album-export's `cover_name`, and its pixels: the whole sheet, wrap included. */
export function coverFile(settings: ExportSettings, album: Album) {
  const cover = album.cover;
  if (!cover) return null;
  const { board, joint, spine, h } = cover.laid;
  const w = 2 * ((board ?? 0) + (joint ?? 0)) + (spine ?? 0);
  const sheet: Preset = {
    ...album.preset,
    page: { w, h: h ?? 0 },
    pagesPerSpread: 1,
    bleedMm: cover.spec.wrapMm,
  };
  return {
    name: `${safeName(`${album.name}_cover`)}.${extension(settings.format)}`,
    ...filePixels(sheet, settings.dpi, "spreads"),
  };
}

/** Spread numbers (from 1) of the spread ids exported; all spreads when `ids` is empty. */
export function spreadNumbers(ids: readonly number[], spreadIds: readonly number[]): number[] {
  const all = spreadIds.map((_, i) => i + 1);
  if (ids.length === 0) return all;
  return all.filter((n) => ids.includes(spreadIds[n - 1] ?? -1));
}

/** `1-3, 5` from sorted spread numbers. */
export function rangeText(numbers: readonly number[]): string {
  const runs: [number, number][] = [];
  for (const n of numbers) {
    const last = runs[runs.length - 1];
    if (last && last[1] + 1 === n) last[1] = n;
    else runs.push([n, n]);
  }
  return runs.map(([a, b]) => (a === b ? `${a}` : `${a}-${b}`)).join(", ");
}

/** Spread ids from text such as `1-10, 12`, or what is wrong with it. */
export function parseRange(
  text: string,
  spreadIds: readonly number[],
): { ids: number[] } | { error: string } {
  const count = spreadIds.length;
  const numbers = new Set<number>();
  const parts = text
    .split(",")
    .map((p) => p.trim())
    .filter(Boolean);
  if (parts.length === 0) return { error: "Type spread numbers, such as 1-10, 12." };
  for (const part of parts) {
    const m = /^(\d+)\s*(?:[-–]\s*(\d+))?$/.exec(part);
    if (!m) return { error: `Type spread numbers, such as 1-10, 12, not “${part}”.` };
    const from = Number(m[1]);
    const to = m[2] === undefined ? from : Number(m[2]);
    const out = [from, to].find((n) => n < 1 || n > count);
    if (out !== undefined) return { error: `Spreads are 1 to ${count}; ${out} is not one.` };
    if (from > to) return { error: `Write ${to}-${from}, smallest first.` };
    for (let n = from; n <= to; n++) numbers.add(n);
  }
  const ids = [...numbers].sort((a, b) => a - b).map((n) => spreadIds[n - 1] ?? -1);
  return { ids };
}

/** A new file kind, keeping the bit depth or the JPEG quality where both have one. */
export function withKind(format: FileKind, kind: FileKind["kind"]): FileKind {
  const bits = "bits" in format ? format.bits : 8;
  const quality = "quality" in format ? format.quality : 95;
  if (kind === "jpeg" || kind === "pdf") return { kind, quality };
  if (kind === "tiff") return { kind, bits, compression: "lzw" };
  return { kind, bits };
}

export function profileName(profile: ProfileChoice): string {
  switch (profile.kind) {
    case "srgb":
      return "sRGB";
    case "adobeRgb":
      return "Adobe RGB (1998)";
    case "displayP3":
      return "Display P3";
    case "icc":
      return profile.path.split(/[\\/]/).pop() || "Lab profile";
  }
}

export function groupIssues(issues: readonly Issue[]) {
  return {
    errors: issues.filter((i) => i.level === "error"),
    warnings: issues.filter((i) => i.level === "warning"),
  };
}

/** Where an issue is: "Spread 3", "Spread 3 background", "Cover" or "Album". */
export function issueWhere(issue: Issue): string {
  if (issue.cover) {
    return issue.element === null && issue.photo !== null ? "Cover background" : "Cover";
  }
  if (issue.spread === null) return "Album";
  const where = `Spread ${issue.spread + 1}`;
  return issue.element === null && issue.photo !== null ? `${where} background` : where;
}

/** A photo out of tone with its spread: which way, and what to do about it. */
const TONE_FIX: Record<ToneShift, string> = {
  warmer: "The photo is much warmer than the others on the spread. Cool it in Adjust, or move it.",
  cooler: "The photo is much cooler than the others on the spread. Warm it in Adjust, or move it.",
  brighter:
    "The photo is much brighter than the others on the spread. Darken it in Adjust, or move it.",
  darker:
    "The photo is much darker than the others on the spread. Brighten it in Adjust, or move it.",
};

/** What is wrong, in a sentence. */
export function issueWhat(issue: Issue): string {
  const p = issue.problem;
  switch (p.kind) {
    case "missing":
      return "The photo's original is missing. Relink it in the Library.";
    case "lowResolution":
      return p.ppi === null
        ? `The photo is too small to print at ${p.dpi} DPI.`
        : `The photo prints at ${Math.round(p.ppi)} PPI, below ${p.dpi} DPI.`;
    case "emptyFrame":
      return "The frame has no photo.";
    case "missingLook":
      return `The photo's look "${p.id}" is not in this project, so it prints without it. Import it again or pick another look.`;
    case "missingFont":
      return `The font ${p.family} is not installed, so the text prints in Poppins. Add the font again or pick another.`;
    case "tone":
      return TONE_FIX[p.shift];
    case "outsideSafeArea":
      return "Text reaches past the safe area, where trimming can cut it.";
    case "inGutter":
      return "Text sits in the gutter, where the fold hides it.";
    case "spineText":
      return "Text on the spine runs over its edges, onto the hinges. Make it smaller.";
    case "onWrap":
      return "The frame lies mostly on the wrap, which folds round the board. Move it onto the cover.";
    case "repeated":
      return `The photo is printed ${p.uses} times; it is first on spread ${p.first + 1}.`;
    case "spreadCount": {
      const range =
        p.min !== null && p.max !== null
          ? `${p.min} to ${p.max}`
          : p.min !== null
            ? `at least ${p.min}`
            : `at most ${p.max ?? 0}`;
      return `The album has ${p.count} spreads; this print takes ${range}.`;
    }
  }
}

/** Why these settings cannot export (as `ExportSettings::check` says), or null. */
export function settingsProblem(s: ExportSettings): string | null {
  if ("quality" in s.format && !(s.format.quality >= 50 && s.format.quality <= 100)) {
    return "JPEG quality is 50 to 100.";
  }
  if ("bits" in s.format && s.format.bits !== 8 && s.format.bits !== 16) {
    return "Files are 8 or 16 bits per channel.";
  }
  if (!(Number.isInteger(s.dpi) && s.dpi >= 72 && s.dpi <= 1200)) {
    return "Resolution is 72 to 1,200 DPI.";
  }
  if (!s.naming.includes("{spread") && !s.naming.includes("{page")) {
    return "File names need {spread} or {page}, so each file gets its own name.";
  }
  if (s.profile.kind === "icc" && s.profile.path.trim() === "") {
    return "Choose the lab's profile file.";
  }
  return null;
}
