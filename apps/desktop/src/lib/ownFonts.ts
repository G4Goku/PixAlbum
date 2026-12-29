/** Texts about the user's own fonts: what adding and removing them did. */

import type { FontEntry, FontsAdded } from "@pixalbum/bindings";

/** Names listed in a message before "and N more". */
const NAMED = 3;

function list(names: readonly string[]): string {
  if (names.length <= NAMED) return names.join(", ");
  return `${names.slice(0, NAMED).join(", ")} and ${names.length - NAMED} more`;
}

/** A short message of what was added, and a note that stays for what the user should know. */
export function addedText(a: FontsAdded): { message: string | null; note: string | null } {
  const s = a.families.length === 1 ? "" : "s";
  const notes: string[] = [];
  if (a.refused.length > 0) notes.push(`Not added: ${a.refused.join("; ")}.`);
  if (a.variable.length > 0) {
    const [is, its] =
      a.variable.length === 1 ? ["is a variable font", "its"] : ["are variable fonts", "their"];
    notes.push(`${list(a.variable)} ${is}: only ${its} normal weight is used.`);
  }
  return {
    message: a.families.length > 0 ? `Added the font${s} ${list(a.families)}` : null,
    note: notes.length > 0 ? notes.join(" ") : null,
  };
}

/** What stays after a removal: the project's copy, for the albums that use the font. */
export function removedText(family: string, albums: readonly string[]): string | null {
  if (albums.length === 0) return null;
  const use = albums.length === 1 ? "uses" : "use";
  return `This project keeps ${family}, because ${list(albums)} ${use} it.`;
}

/** The styles a family has beside its plain one: "Bold, Italic". */
export function stylesText(f: FontEntry): string {
  const names: [string, string][] = [
    ["700", "Bold"],
    ["400i", "Italic"],
    ["700i", "Bold Italic"],
  ];
  const plain = f.files["400"];
  const more = names.filter(([key]) => f.files[key] && f.files[key] !== plain);
  return ["Regular", ...more.map(([, name]) => name)].join(", ");
}
