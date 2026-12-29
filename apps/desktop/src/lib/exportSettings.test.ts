import type {
  ExportSettings,
  Issue_Serialize as Issue,
  Preset_Serialize as Preset,
} from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import {
  filePixels,
  fileStem,
  groupIssues,
  issueWhat,
  issueWhere,
  parseRange,
  profileName,
  rangeText,
  safeName,
  sampleNames,
  settingsProblem,
  spreadNumbers,
  withKind,
} from "./exportSettings";

const settings = (over: Partial<ExportSettings> = {}): ExportSettings => ({
  format: { kind: "jpeg", quality: 95 },
  profile: { kind: "srgb" },
  intent: "relative",
  dpi: 300,
  split: "spreads",
  naming: "{album}_{spread:02}",
  zip: false,
  spreads: [],
  ...over,
});

/** 18 × 12 in pages, two a spread. */
const sheet = (bleedMm: number) =>
  ({ page: { w: 457.2, h: 304.8 }, pagesPerSpread: 2, bleedMm }) as Preset;

const issue = (over: Partial<Issue>): Issue => ({
  level: "warning",
  spread: 2,
  cover: false,
  element: 12,
  photo: 3,
  problem: { kind: "emptyFrame" },
  ...over,
});

describe("file names (as naming.rs writes them)", () => {
  it("fills in album, spread and page", () => {
    expect(fileStem("{album}_{spread:02}", "Anu & Rahul", 3, null)).toBe("Anu & Rahul_03");
    expect(fileStem("{album}-{spread}", "A", 12, null)).toBe("A-12");
    expect(fileStem("p{page:03}", "A", 2, 4)).toBe("p004");
    expect(fileStem("{album}_{spread:02}", "A", 2, 4)).toBe("A_02_04");
    expect(fileStem("{other}_{spread", "A", 1, null)).toBe("{other}_{spread");
  });

  it("are safe everywhere", () => {
    expect(safeName('a/b\\c:d*e?f"g<h>i|j')).toBe("a_b_c_d_e_f_g_h_i_j");
    expect(safeName("  album.  ")).toBe("album");
    expect(safeName("CON")).toBe("_CON");
    expect(safeName("com1.final")).toBe("_com1.final");
    expect(safeName("COMMON")).toBe("COMMON");
    expect(safeName("...")).toBe("album");
    expect(safeName("x".repeat(300))).toHaveLength(120);
    expect(safeName("വിവാഹം_01")).toBe("വിവാഹം_01");
  });

  it("samples the first and last file", () => {
    expect(sampleNames(settings(), "Wedding", 2, [1, 2, 3])).toEqual({
      first: "Wedding_01.jpg",
      last: "Wedding_03.jpg",
    });
    const pages = settings({
      split: "pages",
      format: { kind: "tiff", bits: 16, compression: "lzw" },
    });
    expect(sampleNames(pages, "Wedding", 2, [2, 5])).toEqual({
      first: "Wedding_02_03.tif",
      last: "Wedding_05_10.tif",
    });
    expect(sampleNames(settings(), "Wedding", 2, [])).toBeNull();
    const pdf = settings({ split: "pages", format: { kind: "pdf", quality: 95 } });
    expect(sampleNames(pdf, "Anu: Rahul", 2, [2, 5])).toEqual({
      first: "Anu_ Rahul.pdf",
      last: "Anu_ Rahul.pdf",
    });
  });
});

describe("pixel sizes", () => {
  it("are the spread with bleed at the DPI", () => {
    expect(filePixels(sheet(0), 300, "spreads")).toEqual({ width: 10800, height: 3600 });
    expect(filePixels(sheet(3), 300, "spreads")).toEqual({ width: 10871, height: 3671 });
  });

  it("split at the fold for pages", () => {
    expect(filePixels(sheet(3), 300, "pages")).toEqual({ width: 5435, height: 3671 });
    const single = { ...sheet(3), pagesPerSpread: 1 } as Preset;
    expect(filePixels(single, 300, "pages")).toEqual(filePixels(single, 300, "spreads"));
  });
});

describe("spread ranges", () => {
  const ids = [10, 11, 12, 13, 14];

  it("turn ids into numbers and back", () => {
    expect(spreadNumbers([], ids)).toEqual([1, 2, 3, 4, 5]);
    expect(spreadNumbers([14, 10, 11, 99], ids)).toEqual([1, 2, 5]);
    expect(rangeText([1, 2, 3, 5])).toBe("1-3, 5");
    expect(parseRange("1-3, 5", ids)).toEqual({ ids: [10, 11, 12, 14] });
    expect(parseRange(" 4–5,4 ", ids)).toEqual({ ids: [13, 14] });
  });

  it("say what is wrong", () => {
    expect(parseRange("", ids)).toEqual({ error: "Type spread numbers, such as 1-10, 12." });
    expect(parseRange("2-9", ids)).toEqual({ error: "Spreads are 1 to 5; 9 is not one." });
    expect(parseRange("0", ids)).toEqual({ error: "Spreads are 1 to 5; 0 is not one." });
    expect(parseRange("4-2", ids)).toEqual({ error: "Write 2-4, smallest first." });
    expect(parseRange("one", ids)).toEqual({
      error: "Type spread numbers, such as 1-10, 12, not “one”.",
    });
  });
});

describe("formats and profiles", () => {
  it("keep the bit depth when switching", () => {
    expect(withKind({ kind: "png", bits: 16 }, "tiff")).toEqual({
      kind: "tiff",
      bits: 16,
      compression: "lzw",
    });
    expect(withKind({ kind: "jpeg", quality: 90 }, "png")).toEqual({ kind: "png", bits: 8 });
    expect(withKind({ kind: "tiff", bits: 16, compression: "none" }, "jpeg")).toEqual({
      kind: "jpeg",
      quality: 95,
    });
    // PDF pages are JPEGs: the quality carries over both ways.
    expect(withKind({ kind: "jpeg", quality: 90 }, "pdf")).toEqual({ kind: "pdf", quality: 90 });
    expect(withKind({ kind: "pdf", quality: 88 }, "jpeg")).toEqual({ kind: "jpeg", quality: 88 });
    expect(withKind({ kind: "pdf", quality: 88 }, "tiff")).toEqual({
      kind: "tiff",
      bits: 8,
      compression: "lzw",
    });
  });

  it("name the profile", () => {
    expect(profileName({ kind: "adobeRgb" })).toBe("Adobe RGB (1998)");
    expect(profileName({ kind: "icc", path: "C:\\Labs\\Matte Lustre.icc" })).toBe(
      "Matte Lustre.icc",
    );
  });
});

describe("issues", () => {
  it("group by level and say where and what", () => {
    const missing = issue({
      level: "error",
      element: null,
      photo: 4,
      problem: { kind: "missing" },
    });
    const count = issue({
      spread: null,
      element: null,
      photo: null,
      problem: { kind: "spreadCount", count: 40, min: 10, max: 30 },
    });
    const { errors, warnings } = groupIssues([count, missing, issue({})]);
    expect(errors).toEqual([missing]);
    expect(warnings).toHaveLength(2);
    expect(issueWhere(missing)).toBe("Spread 3 background");
    expect(issueWhere(issue({}))).toBe("Spread 3");
    expect(issueWhere(count)).toBe("Album");
    const spine = issue({ spread: null, cover: true, photo: null, problem: { kind: "spineText" } });
    expect(issueWhere(spine)).toBe("Cover");
    expect(issueWhere(issue({ spread: null, cover: true, element: null }))).toBe(
      "Cover background",
    );
    expect(issueWhat(spine)).toContain("runs over its edges");
    expect(issueWhat(issue({ cover: true, problem: { kind: "onWrap" } }))).toContain("wrap");
    expect(issueWhat(count)).toBe("The album has 40 spreads; this print takes 10 to 30.");
    expect(issueWhat(issue({ problem: { kind: "lowResolution", ppi: 151.6, dpi: 300 } }))).toBe(
      "The photo prints at 152 PPI, below 300 DPI.",
    );
    expect(issueWhat(issue({ problem: { kind: "repeated", uses: 2, first: 0 } }))).toBe(
      "The photo is printed 2 times; it is first on spread 1.",
    );
    expect(issueWhat(issue({ problem: { kind: "missingFont", family: "Nila" } }))).toContain(
      "The font Nila is not installed",
    );
    expect(issueWhat(issue({ problem: { kind: "missingLook", id: "night" } }))).toBe(
      'The photo\'s look "night" is not in this project, so it prints without it. Import it again or pick another look.',
    );
    expect(issueWhat(issue({ problem: { kind: "tone", shift: "cooler", by: 18 } }))).toBe(
      "The photo is much cooler than the others on the spread. Warm it in Adjust, or move it.",
    );
    expect(issueWhat(issue({ problem: { kind: "tone", shift: "darker", by: 30 } }))).toContain(
      "Brighten it in Adjust",
    );
  });
});

describe("settings problems", () => {
  it("mirror the export's own check", () => {
    expect(settingsProblem(settings())).toBeNull();
    expect(settingsProblem(settings({ format: { kind: "jpeg", quality: 40 } }))).toBe(
      "JPEG quality is 50 to 100.",
    );
    expect(settingsProblem(settings({ format: { kind: "pdf", quality: 101 } }))).toBe(
      "JPEG quality is 50 to 100.",
    );
    expect(settingsProblem(settings({ format: { kind: "pdf", quality: 95 } }))).toBeNull();
    expect(settingsProblem(settings({ format: { kind: "png", bits: 12 } }))).toBe(
      "Files are 8 or 16 bits per channel.",
    );
    expect(settingsProblem(settings({ dpi: 50 }))).toBe("Resolution is 72 to 1,200 DPI.");
    expect(settingsProblem(settings({ naming: "{album}" }))).toBe(
      "File names need {spread} or {page}, so each file gets its own name.",
    );
    expect(settingsProblem(settings({ naming: "p{page}" }))).toBeNull();
    expect(settingsProblem(settings({ profile: { kind: "icc", path: " " } }))).toBe(
      "Choose the lab's profile file.",
    );
  });
});
