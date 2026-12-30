// The Auto Build form: its choices, the title from a blueprint's fields, what goes to the app,
// and the preview in words.
import type {
  Album_Serialize as Album,
  BlueprintField,
  BlueprintItem,
  BuildChoice_Deserialize as BuildChoice,
  BuildDesigns,
  BuildPhotos,
  BuildPreview_Serialize as BuildPreview,
  Pacing,
} from "@pixalbum/bindings";
import { spreadsText } from "./album";

/** The most spreads an album has (album-doc's MAX_SPREADS). */
export const MAX_BUILD_SPREADS = 500;

export interface BuildForm {
  photos: BuildPhotos;
  /** 0 for any. */
  minStars: number;
  /** "auto": the blueprint's pacing, else the style's. */
  pacing: Pacing | "auto";
  /** null: as many as the pacing gives. */
  spreads: number | null;
  blueprint: string | null;
  /** What the user typed for each title field. */
  fields: Record<string, string>;
  titleSpread: boolean;
  /** null: the first photo's day. */
  subtitle: string | null;
  seed: number;
  designs: BuildDesigns;
  /** Also designs with places for words: only when the user asks, so off in every new form. */
  words: boolean;
}

/** The one field a title has without a blueprint. */
export const TITLE_FIELD: BlueprintField = { key: "title", label: "Title" };

/** Whether any frame of the album holds a photo: building then replaces work. */
export function albumHasPhotos(album: Album): boolean {
  return album.spreads.some((s) => s.elements.some((e) => e.kind === "photo" && e.photo !== null));
}

/** The text of the album's title spread (Auto Build's first spread), if it has one. */
export function currentTitle(album: Album): { title: string; subtitle: string } | null {
  const first = album.spreads[0];
  if (first?.template !== "title") return null;
  const texts = first.elements.flatMap((e) => (e.kind === "text" ? [e.text] : []));
  if (!texts[0]?.trim()) return null;
  return { title: texts[0], subtitle: texts[1] ?? "" };
}

/** A seed the app takes (a u32). */
export function newSeed(): number {
  return Math.floor(Math.random() * 0x1_0000_0000) >>> 0;
}

export function blueprintFor(
  event: string | null,
  list: readonly BlueprintItem[],
): BlueprintItem | null {
  return list.find((b) => event !== null && b.events.includes(event)) ?? null;
}

export function defaultForm(blueprint: BlueprintItem | null, seed: number): BuildForm {
  return {
    photos: "auto",
    minStars: 0,
    pacing: "auto",
    spreads: null,
    blueprint: blueprint?.id ?? null,
    fields: {},
    titleSpread: true,
    subtitle: null,
    seed,
    designs: "auto",
    words: false,
  };
}

export function titleFields(blueprint: BlueprintItem | null): BlueprintField[] {
  return blueprint ? blueprint.fields : [TITLE_FIELD];
}

/** `pattern` with each `{key}` filled in, or null while one of them is blank. */
export function fillTitle(pattern: string, values: Record<string, string>): string | null {
  let blank = false;
  const text = pattern.replace(/\{(\w+)\}/g, (_, key: string) => {
    const v = values[key]?.trim() ?? "";
    if (!v) blank = true;
    return v;
  });
  return blank ? null : text.trim();
}

/** The title spread's text: the filled-in blueprint title, else `fallback` (the title the
 * album has, or its name). */
export function titleText(form: BuildForm, blueprint: BlueprintItem | null, fallback: string) {
  return fillTitle(blueprint?.title ?? "{title}", form.fields) ?? fallback;
}

/** What is wrong with the form, if anything. */
export function formProblem(form: BuildForm): string | null {
  if (form.spreads === null) return null;
  const least = form.titleSpread ? 2 : 1;
  if (!Number.isInteger(form.spreads) || form.spreads < least || form.spreads > MAX_BUILD_SPREADS)
    return `Ask for ${least} to ${MAX_BUILD_SPREADS} spreads.`;
  return null;
}

/** What goes to `albumBuildPreview` and `albumBuild`. */
export function toChoice(
  form: BuildForm,
  blueprint: BlueprintItem | null,
  fallback: string,
  firstDay: string | null,
): BuildChoice {
  return {
    photos: form.photos,
    minStars: form.minStars,
    pacing: form.pacing === "auto" ? (blueprint?.pacing ?? null) : form.pacing,
    spreads: form.spreads,
    blueprint: blueprint?.id ?? null,
    title: form.titleSpread ? titleText(form, blueprint, fallback) : "",
    subtitle: form.titleSpread ? (form.subtitle ?? firstDay ?? "") : "",
    seed: form.seed,
    designs: form.designs,
    words: form.words && form.designs !== "simple",
  };
}

function photosText(n: number, picks: boolean): string {
  const noun = picks ? (n === 1 ? "pick" : "picks") : n === 1 ? "photo" : "photos";
  return `${n} ${noun}`;
}

const DESIGNS: Record<BuildDesigns, string> = {
  auto: "Auto",
  creative: "Creative",
  mixed: "Mixed",
  simple: "Simple",
};

/** How much of the album designs the build uses. */
function designsText(p: BuildPreview): string {
  if (p.designs === "simple") return "Simple: plain layouts only.";
  const uses = p.designSpreads === 1 ? "uses an album design" : "use album designs";
  return `${DESIGNS[p.designs]}: ${p.designSpreads} of ${spreadsText(p.spreads)} ${uses}.`;
}

/** The preview's headline and notes, in words. */
export function previewLines(p: BuildPreview): { headline: string; notes: string[] } {
  const chapters = p.chapters.length === 1 ? "1 chapter" : `${p.chapters.length} chapters`;
  const notes: string[] = [designsText(p)];
  if (p.noRoom > 0)
    notes.push(`${photosText(p.noRoom, false)} left out: the spreads asked for hold fewer.`);
  if (p.tooSmall > 0)
    notes.push(`${photosText(p.tooSmall, false)} left out: too small to print at this size.`);
  if (p.extras > 0) {
    const shots = p.extras === 1 ? "1 extra burst shot" : `${p.extras} extra burst shots`;
    notes.push(`${shots} left out: the best shot of each burst is in.`);
  }
  if (p.lowPpi > 0) notes.push(`${photosText(p.lowPpi, false)} placed below the print resolution.`);
  return {
    headline: `${photosText(p.photos, p.picks)} → ${spreadsText(p.spreads)} in ${chapters}`,
    notes,
  };
}
