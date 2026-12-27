import type {
  Album_Serialize as Album,
  AlbumView_Serialize as AlbumView,
  CoverSpec,
  ExportSettings,
  Preset_Serialize as Preset,
  Spread_Serialize as Spread,
} from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import { coverAlbum, isCover, PAPERS, shownAlbum, spineText } from "./cover";
import { pageBoxes } from "./editor/align";
import { spreadGuides } from "./editor/guides";
import { pageTargets } from "./editor/snap";
import { coverFile } from "./exportSettings";

const preset = {
  id: "sq30",
  name: "30 × 30 cm",
  page: { w: 300, h: 300 },
  pagesPerSpread: 2,
  bleedMm: 3,
  safeMm: 8,
  gutterMm: 6,
} as Preset;

// Boards 303 × 306 (3 mm overhang), 8 mm joints, a 14.5 mm spine, 18 mm wrap.
const parts = { board: 303, joint: 8, spine: 14.5, h: 306 };
const sheet = {
  ...preset,
  id: "cover",
  name: "Cover",
  page: { w: 636.5, h: 306 },
  pagesPerSpread: 1,
  bleedMm: 18,
} as Preset;
const spec: CoverSpec = {
  paper: "layflat",
  wrapMm: 18,
  jointMm: 8,
  overhangMm: 3,
  boardsMm: 5,
};
const spread = (id: number) => ({ id, elements: [] }) as unknown as Spread;

function view(cover = true): AlbumView {
  const album = {
    name: "Wedding",
    preset,
    spreads: [spread(1), spread(2)],
    cover: cover ? { spread: spread(9), spec, laid: parts } : undefined,
  } as unknown as Album;
  return {
    album,
    cover: cover ? { preset: sheet, parts, estimateMm: 14.5 } : null,
  } as unknown as AlbumView;
}

describe("the cover view", () => {
  it("is the album on the cover's sheet with one spread, the cover's", () => {
    const v = view();
    const shown = coverAlbum(v);
    expect(shown?.preset).toBe(sheet);
    expect(shown?.spreads.map((s) => s.id)).toEqual([9]);
    expect(shown).not.toHaveProperty("cover");
    expect(coverAlbum(v)).toBe(shown);
    expect(coverAlbum(view(false))).toBeNull();
  });

  it("shows the cover for its id and the album for a spread's", () => {
    const v = view();
    expect(isCover(v.album, 9)).toBe(true);
    expect(isCover(v.album, 1)).toBe(false);
    expect(shownAlbum(v, 9)).toMatchObject({ index: 0, cover: true });
    expect(shownAlbum(v, 2)).toEqual({ album: v.album, index: 1, cover: false });
  });

  it("says where the spine width comes from", () => {
    expect(spineText(spec, 14.5, 20)).toBe("Spine 14.5 mm, from 20 spreads of lay-flat board");
    expect(spineText({ ...spec, spineMm: 16 }, 16, 20)).toBe("Spine 16 mm, as the lab gave it");
    expect(PAPERS.map((p) => p.id)).toContain("layflat");
  });
});

describe("cover guides", () => {
  coverAlbum(view());
  const g = spreadGuides(sheet);

  it("mark the wrap as bleed, both boards, the joints and the spine", () => {
    expect(g.trim).toEqual({ x: 0, y: 0, w: 636.5, h: 306 });
    expect(g.bleed).toEqual({ x: -18, y: -18, w: 672.5, h: 342 });
    expect(g.fold).toBeNull();
    expect(g.cover?.boards).toEqual([
      { x: 0, y: 0, w: 303, h: 306 },
      { x: 333.5, y: 0, w: 303, h: 306 },
    ]);
    expect(g.cover?.spine).toEqual({ x: 311, y: 0, w: 14.5, h: 306 });
    expect(g.cover?.joints.map((j) => j.x)).toEqual([303, 325.5]);
    expect(g.safe).toEqual([
      { x: 8, y: 8, w: 287, h: 290 },
      { x: 341.5, y: 8, w: 287, h: 290 },
    ]);
  });

  it("align to the back, the spine or the front, and snap to their centres", () => {
    expect(pageBoxes(g).map((b) => [b.l, b.r])).toEqual([
      [0, 303],
      [311, 325.5],
      [333.5, 636.5],
    ]);
    const xs = pageTargets(g).x.map((t) => t.at);
    for (const x of [151.5, 318.25, 485]) expect(xs).toContain(x);
  });
});

describe("the cover's file", () => {
  const settings = { format: { kind: "jpeg", quality: 95 }, dpi: 300 } as ExportSettings;

  it("is the whole sheet with its wrap, named after the album", () => {
    const file = coverFile(settings, view().album);
    // (636.5 + 36) mm × (306 + 36) mm at 300 DPI.
    expect(file).toEqual({ name: "Wedding_cover.jpg", width: 7943, height: 4039 });
    expect(coverFile(settings, view(false).album)).toBeNull();
    const pdf = { ...settings, format: { kind: "pdf", quality: 95 } } as ExportSettings;
    expect(coverFile(pdf, view().album)?.name).toBe("Wedding_cover.pdf");
  });
});
