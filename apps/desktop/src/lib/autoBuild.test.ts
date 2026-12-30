import type {
  Album_Serialize as Album,
  BlueprintItem,
  BuildPreview_Serialize as BuildPreview,
} from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import {
  albumHasPhotos,
  blueprintFor,
  currentTitle,
  defaultForm,
  fillTitle,
  formProblem,
  newSeed,
  previewLines,
  TITLE_FIELD,
  titleFields,
  toChoice,
} from "./autoBuild";

const kerala: BlueprintItem = {
  id: "kerala-hindu-wedding",
  name: "Kerala Hindu wedding",
  events: ["wedding-kerala", "wedding-south-indian"],
  pacing: "balanced",
  title: "{bride} & {groom}",
  fields: [
    { key: "bride", label: "Bride" },
    { key: "groom", label: "Groom" },
  ],
  chapters: ["Getting ready", "Muhurtham", "Reception"],
};

describe("auto build form", () => {
  it("finds the event's blueprint", () => {
    expect(blueprintFor("wedding-south-indian", [kerala])?.id).toBe(kerala.id);
    expect(blueprintFor("conference", [kerala])).toBeNull();
    expect(blueprintFor(null, [kerala])).toBeNull();
    expect(defaultForm(kerala, 7)).toMatchObject({ blueprint: kerala.id, seed: 7, spreads: null });
  });

  it("fills the title only when every field has a value", () => {
    expect(fillTitle("{bride} & {groom}", { bride: " Anu ", groom: "Rahul" })).toBe("Anu & Rahul");
    expect(fillTitle("{bride} & {groom}", { bride: "Anu" })).toBeNull();
    expect(fillTitle("{name} turns {age}", { name: "Mia", age: "5" })).toBe("Mia turns 5");
    expect(titleFields(null)).toEqual([TITLE_FIELD]);
    expect(titleFields(kerala)).toHaveLength(2);
  });

  it("makes the choice the app takes", () => {
    const form = { ...defaultForm(kerala, 3), fields: { bride: "Anu" } };
    const named = toChoice(form, kerala, "Wedding album", "24 December 2026");
    expect(named).toMatchObject({
      title: "Wedding album",
      subtitle: "24 December 2026",
      pacing: "balanced",
      blueprint: kerala.id,
      seed: 3,
    });
    const full = {
      ...form,
      fields: { bride: "Anu", groom: "Rahul" },
      subtitle: "",
      pacing: "dense" as const,
    };
    expect(toChoice(full, kerala, "x", "24 December 2026")).toMatchObject({
      title: "Anu & Rahul",
      subtitle: "",
      pacing: "dense",
    });
    const plain = { ...defaultForm(null, 1), fields: { title: "Our trip" } };
    expect(toChoice(plain, null, "Album", null)).toMatchObject({ title: "Our trip", pacing: null });
    expect(toChoice({ ...plain, titleSpread: false }, null, "Album", "day")).toMatchObject({
      title: "",
      subtitle: "",
    });
  });

  it("asks for no words until told to, and none on plain layouts", () => {
    const form = defaultForm(kerala, 1);
    const sent = (patch: Partial<typeof form>) =>
      toChoice({ ...form, ...patch }, kerala, "x", null);
    expect(sent({})).toMatchObject({ designs: "auto", words: false });
    expect(sent({ designs: "mixed", words: true })).toMatchObject({
      designs: "mixed",
      words: true,
    });
    expect(sent({ designs: "simple", words: true })).toMatchObject({ words: false });
  });

  it("checks the spread count", () => {
    const form = defaultForm(null, 1);
    expect(formProblem(form)).toBeNull();
    expect(formProblem({ ...form, spreads: 1 })).toBe("Ask for 2 to 500 spreads.");
    expect(formProblem({ ...form, spreads: 1, titleSpread: false })).toBeNull();
    expect(formProblem({ ...form, spreads: 2.5 })).not.toBeNull();
    expect(formProblem({ ...form, spreads: 501 })).not.toBeNull();
  });

  it("knows when a build would replace placed photos", () => {
    const spread = (elements: unknown[]) => ({ elements });
    const album = (spreads: unknown[]) => ({ spreads }) as unknown as Album;
    expect(albumHasPhotos(album([spread([])]))).toBe(false);
    expect(albumHasPhotos(album([spread([{ kind: "photo", photo: null }])]))).toBe(false);
    expect(albumHasPhotos(album([spread([{ kind: "photo", photo: { id: 1, fp: "a" } }])]))).toBe(
      true,
    );
  });

  it("reads the title spread a rebuild keeps", () => {
    const text = (t: string) => ({ kind: "text", text: t });
    const album = (template: string | null, elements: unknown[]) =>
      ({ spreads: [{ template, elements }] }) as unknown as Album;
    expect(currentTitle(album("title", [text("Anu & Rahul"), text("20 December 2026")]))).toEqual({
      title: "Anu & Rahul",
      subtitle: "20 December 2026",
    });
    expect(currentTitle(album("title", [text("Anu & Rahul")]))?.subtitle).toBe("");
    expect(currentTitle(album("s6-grid", [text("Anu & Rahul")]))).toBeNull();
    expect(currentTitle(album("title", [text("  ")]))).toBeNull();
  });

  it("draws seeds the app takes", () => {
    for (let i = 0; i < 20; i++) {
      const s = newSeed();
      expect(Number.isInteger(s) && s >= 0 && s <= 0xffff_ffff).toBe(true);
    }
  });
});

describe("auto build preview", () => {
  const preview: BuildPreview = {
    designs: "creative",
    designSpreads: 24,
    photos: 312,
    picks: true,
    chapters: [
      { name: "Getting ready", spreads: 4, photos: 40 },
      { name: "Reception", spreads: 26, photos: 260 },
    ],
    spreads: 31,
    noRoom: 12,
    tooSmall: 1,
    extras: 3,
    lowPpi: 0,
    firstDay: "24 December 2026",
  };

  it("says what the build makes and what it leaves out", () => {
    const { headline, notes } = previewLines(preview);
    expect(headline).toBe("312 picks → 31 spreads in 2 chapters");
    expect(notes).toEqual([
      "Creative: 24 of 31 spreads use album designs.",
      "12 photos left out: the spreads asked for hold fewer.",
      "1 photo left out: too small to print at this size.",
      "3 extra burst shots left out: the best shot of each burst is in.",
    ]);
    const one = previewLines({
      ...preview,
      photos: 1,
      picks: false,
      spreads: 1,
      chapters: preview.chapters.slice(0, 1),
      noRoom: 0,
      tooSmall: 0,
      extras: 0,
      lowPpi: 2,
      designs: "simple",
      designSpreads: 0,
    });
    expect(one.headline).toBe("1 photo → 1 spread in 1 chapter");
    expect(one.notes).toEqual([
      "Simple: plain layouts only.",
      "2 photos placed below the print resolution.",
    ]);
    const mixed = previewLines({ ...preview, designs: "mixed", designSpreads: 1 });
    expect(mixed.notes[0]).toBe("Mixed: 1 of 31 spreads uses an album design.");
  });
});
