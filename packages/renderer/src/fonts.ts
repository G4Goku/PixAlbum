/**
 * The bundled fonts (`assets/fonts/fonts.json`), resolved like `album-doc`'s `fonts.rs`, and a
 * CanvasKit font set that takes font files as they arrive (the editor loads them on demand).
 */

import type { CanvasKit, FontCollection, Paragraph, TypefaceFontProvider } from "canvaskit-wasm";
import catalogJson from "../../../assets/fonts/fonts.json";

export type StyleKey = "400" | "400i" | "700" | "700i";
export type FontGroup = "serif" | "sans" | "script" | "indic";

export interface FontFamily {
  family: string;
  group: FontGroup;
  /** A word in the family's own script, for the font picker. */
  sample: string;
  /** Unicode ranges (`"0D00-0D7F"`) of a fallback family's script. */
  ranges?: string[];
  /** Style key → file under `assets/fonts/`. */
  files: Partial<Record<StyleKey, string>>;
}

export interface FontCatalog {
  default: string;
  fallbacks: string[];
  families: FontFamily[];
}

export const FONTS = catalogJson as FontCatalog;

export function fontFamily(name: string): FontFamily | undefined {
  return FONTS.families.find((f) => f.family === name);
}

/** The family a text box is drawn in: its own when bundled, else the default. */
export function resolveFamily(name: string): FontFamily {
  const family = fontFamily(name) ?? fontFamily(FONTS.default);
  if (!family) throw new Error("The default font is not bundled.");
  return family;
}

export interface FaceStyle {
  key: StyleKey;
  weight: 400 | 700;
  italic: boolean;
}

/** The closest style the family has: bold from weight 600, italic only where it exists. */
export function faceStyle(family: FontFamily, weight: number, italic: boolean): FaceStyle {
  const bold = weight >= 600 && family.files["700"] !== undefined;
  const base = bold ? "700" : "400";
  const key: StyleKey = italic && family.files[`${base}i`] ? `${base}i` : base;
  return { key, weight: bold ? 700 : 400, italic: key.endsWith("i") };
}

/** The families Paragraph tries, in order: the chosen one, the script fallbacks, the default. */
export function fontStack(name: string): string[] {
  const stack = [resolveFamily(name).family];
  for (const f of [...FONTS.fallbacks, FONTS.default]) if (!stack.includes(f)) stack.push(f);
  return stack;
}

function parseRanges(f: FontFamily): [number, number][] {
  return (f.ranges ?? []).map((r) => {
    const [a = "0", b = a] = r.split("-");
    return [Number.parseInt(a, 16), Number.parseInt(b, 16)];
  });
}

const SCRIPTS = FONTS.fallbacks.map((name) => {
  const f = resolveFamily(name);
  return { family: f, ranges: parseRanges(f) };
});

export interface TextLike {
  text: string;
  font: string;
  weight: number;
  italic: boolean;
}

/**
 * The files a text needs: its family's style, the fallback family of each Indian script it
 * uses, and the default family (for characters its own family lacks).
 */
export function filesFor(t: TextLike): string[] {
  const own = resolveFamily(t.font);
  const families = new Set<FontFamily>([own, resolveFamily(FONTS.default)]);
  for (const char of t.text) {
    const code = char.codePointAt(0) ?? 0;
    if (code < 0x900) continue;
    for (const s of SCRIPTS) {
      if (s.ranges.some(([a, b]) => code >= a && code <= b)) families.add(s.family);
    }
  }
  const files: string[] = [];
  for (const f of families) {
    const file = f.files[faceStyle(f, t.weight, t.italic).key];
    if (file) files.push(file);
  }
  return files;
}

/** Every bundled file, for export-like uses (tests). */
export function allFiles(): string[] {
  return FONTS.families.flatMap((f) => Object.values(f.files));
}

const FAMILY_OF_FILE = new Map(
  FONTS.families.flatMap((f) => Object.values(f.files).map((file) => [file, f.family] as const)),
);

/** How many laid-out paragraphs to keep for redraws. */
const CACHE_SIZE = 300;

/**
 * The fonts CanvasKit has been given, and paragraphs laid out with them. Adding fonts starts a
 * fresh font collection, since Paragraph caches failed family lookups.
 */
export class FontSet {
  private readonly provider: TypefaceFontProvider;
  private current: FontCollection | null = null;
  private readonly loaded = new Set<string>();
  private readonly paragraphs = new Map<string, Paragraph>();

  constructor(readonly ck: CanvasKit) {
    this.provider = ck.TypefaceFontProvider.Make();
  }

  has(file: string): boolean {
    return this.loaded.has(file);
  }

  /** The files of `files` not given yet. */
  missing(files: string[]): string[] {
    return files.filter((f) => !this.loaded.has(f));
  }

  add(file: string, bytes: ArrayBuffer): void {
    const family = FAMILY_OF_FILE.get(file);
    if (!family || this.loaded.has(file)) return;
    this.provider.registerFont(bytes, family);
    this.loaded.add(file);
    this.reset();
  }

  get collection(): FontCollection {
    if (!this.current) {
      this.current = this.ck.FontCollection.Make();
      this.current.setDefaultFontManager(this.provider);
    }
    return this.current;
  }

  /** A cached paragraph for `key`, made by `make` on a miss. */
  paragraph(key: string, make: () => Paragraph): Paragraph {
    const hit = this.paragraphs.get(key);
    if (hit) {
      this.paragraphs.delete(key);
      this.paragraphs.set(key, hit);
      return hit;
    }
    const made = make();
    this.paragraphs.set(key, made);
    if (this.paragraphs.size > CACHE_SIZE) {
      const [oldest, p] = this.paragraphs.entries().next().value ?? [];
      if (oldest !== undefined && p) {
        this.paragraphs.delete(oldest);
        p.delete();
      }
    }
    return made;
  }

  private reset(): void {
    for (const p of this.paragraphs.values()) p.delete();
    this.paragraphs.clear();
    this.current?.delete();
    this.current = null;
  }

  delete(): void {
    this.reset();
    this.provider.delete();
  }
}
