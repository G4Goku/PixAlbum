/**
 * The cover in the editor. Rust sends the cover's sheet (a preset whose trim is the visible
 * cover and whose bleed is the wrap) and where its parts are; the editor draws the cover as an
 * album of one spread on that sheet, so the canvas, strip, guides and tools work unchanged.
 */

import type {
  Album_Serialize as Album,
  AlbumView_Serialize as AlbumView,
  CoverBox,
  CoverSpec,
  Preset_Serialize as Preset,
} from "@pixalbum/bindings";
import papersJson from "../../../../assets/covers/papers.json";

export interface Paper {
  id: string;
  name: string;
  /** Millimetres a sheet. */
  mm: number;
}

/** The papers a spine is worked out for (`assets/covers/papers.json`, as album-doc reads it). */
export const PAPERS: readonly Paper[] = (papersJson as { papers: Paper[] }).papers;

/** The parts of each cover sheet the editor has drawn, by its preset. */
const parts = new WeakMap<Preset, CoverBox>();

/** Where the parts of a cover sheet are, when `preset` is one. */
export function coverParts(preset: Preset): CoverBox | undefined {
  return parts.get(preset);
}

const views = new WeakMap<AlbumView, Album>();

/** The cover as an album of one spread on its sheet, or null when the album has none. */
export function coverAlbum(view: AlbumView): Album | null {
  const { album, cover } = view;
  if (!album.cover || !cover) return null;
  const known = views.get(view);
  if (known) return known;
  parts.set(cover.preset, cover.parts);
  const { cover: own, ...rest } = album;
  const shown: Album = { ...rest, preset: cover.preset, spreads: [own.spread] };
  views.set(view, shown);
  return shown;
}

/** Whether `spreadId` is the cover's spread. */
export function isCover(album: Album, spreadId: number | null): boolean {
  return spreadId !== null && album.cover?.spread.id === spreadId;
}

/** What the editor shows for `spreadId`: the album and the spread's index in it. */
export function shownAlbum(
  view: AlbumView,
  spreadId: number | null,
): { album: Album; index: number; cover: boolean } {
  if (isCover(view.album, spreadId)) {
    const album = coverAlbum(view);
    if (album) return { album, index: 0, cover: true };
  }
  const index = view.album.spreads.findIndex((s) => s.id === spreadId);
  return { album: view.album, index, cover: false };
}

/** The spine's width in mm, at most one decimal: "14.5". */
export function mmText(mm: number): string {
  return String(Math.round(mm * 10) / 10);
}

/** "Spine 14.5 mm, from 20 spreads of lay-flat board" or "Spine 20 mm, as the lab gave it". */
export function spineText(spec: CoverSpec, spineMm: number, spreads: number): string {
  if (spec.spineMm !== null && spec.spineMm !== undefined) {
    return `Spine ${mmText(spineMm)} mm, as the lab gave it`;
  }
  const paper = PAPERS.find((p) => p.id === spec.paper)?.name.toLowerCase() ?? spec.paper;
  const what = spreads === 1 ? "1 spread" : `${spreads} spreads`;
  return `Spine ${mmText(spineMm)} mm, from ${what} of ${paper}`;
}
