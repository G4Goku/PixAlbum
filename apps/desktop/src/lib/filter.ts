import type { PhotoSort } from "@pixalbum/bindings";

/** Colour labels in the catalog's order: `PhotoColumns.label` holds 1 + the index here. */
export const LABELS = ["red", "yellow", "green", "blue", "purple"] as const;
export type Label = (typeof LABELS)[number];

export const LABEL_COLORS: Record<Label, string> = {
  red: "#e5484d",
  yellow: "#f5d90a",
  green: "#46a758",
  blue: "#3e8bf0",
  purple: "#8e4ec6",
};

export type FlagChip = "any" | "pick" | "reject" | "none";

/** The toolbar's quick filters. They become filter text, the same language MCP uses. */
export interface FilterChips {
  /** At least this many stars; 0 means any. */
  minRating: number;
  flag: FlagChip;
  /** Any of these labels; empty means any. */
  labels: readonly Label[];
}

export const NO_CHIPS: FilterChips = { minRating: 0, flag: "any", labels: [] };

/** True when no chip narrows the list. */
export function chipsEmpty(chips: FilterChips): boolean {
  return chips.minRating === 0 && chips.flag === "any" && chips.labels.length === 0;
}

/**
 * The filter text for `chips` plus what the person typed, e.g.
 * `rating>=3 and flag:pick and (label:red or label:green) and (camera:"Z 6")`, inside `scope`
 * (the Cull page's bucket) when there is one.
 */
export function buildFilter(chips: FilterChips, typed: string, scope = ""): string {
  const own = ownFilter(chips, typed);
  const within = scope.trim();
  if (!within) return own;
  return own ? `(${within}) and ${own}` : within;
}

function ownFilter(chips: FilterChips, typed: string): string {
  const parts: string[] = [];
  if (chips.minRating > 0) parts.push(`rating>=${chips.minRating}`);
  if (chips.flag !== "any") parts.push(`flag:${chips.flag}`);
  if (chips.labels.length === 1) parts.push(`label:${chips.labels[0]}`);
  if (chips.labels.length > 1) {
    parts.push(`(${chips.labels.map((l) => `label:${l}`).join(" or ")})`);
  }
  const text = typed.trim();
  if (text) parts.push(parts.length > 0 ? `(${text})` : text);
  return parts.join(" and ");
}

export function toggleLabel(chips: FilterChips, label: Label): FilterChips {
  const labels = chips.labels.includes(label)
    ? chips.labels.filter((l) => l !== label)
    : LABELS.filter((l) => l === label || chips.labels.includes(l));
  return { ...chips, labels };
}

export const SORTS: readonly { id: PhotoSort; label: string }[] = [
  { id: "time", label: "Capture time" },
  { id: "name", label: "File name" },
  { id: "rating", label: "Rating" },
  { id: "score", label: "Keep score" },
  { id: "imported", label: "Import order" },
];

/** "1,204 photos" or "312 of 1,204 photos". */
export function countLine(shown: number, total: number): string {
  const fmt = (n: number) => n.toLocaleString("en-US");
  const noun = total === 1 ? "photo" : "photos";
  return shown === total ? `${fmt(total)} ${noun}` : `${fmt(shown)} of ${fmt(total)} ${noun}`;
}
