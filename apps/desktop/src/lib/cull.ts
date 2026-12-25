import type { PhotoColumns } from "@pixalbum/bindings";
import type { PaletteCommand } from "./palette";

/** `PhotoColumns.score` of a photo not checked yet (`album_catalog::NOT_CHECKED`). */
export const NOT_CHECKED = 255;

/** Issue bits from the photo checks, as `album_catalog::ISSUES` sets them. */
export const ISSUE = { soft: 1, dark: 2, bright: 4, noisy: 8, dup: 16 } as const;

export type BucketId =
  | "all"
  | "rejects"
  | "soft"
  | "dark"
  | "bright"
  | "noisy"
  | "extras"
  | "picks"
  | "bursts"
  | "waiting";

export interface Bucket {
  id: BucketId;
  label: string;
  /** The photos it holds, in the filter language shared with MCP. */
  filter: string;
  /** What its button does to the photos it shows. */
  action: "reject" | "pick" | null;
  /** Shown under the bucket above it. */
  indent: boolean;
  /** Said when it is empty. */
  empty: string;
}

const unmarked = (filter: string) => `${filter} and flag:none`;

/** The Cull page's buckets. Those with an action hold unmarked photos only, so they empty as
 * the photos are picked or rejected. */
export const BUCKETS: readonly Bucket[] = [
  {
    id: "all",
    label: "All photos",
    filter: "",
    action: null,
    indent: false,
    empty: "No photos yet.",
  },
  {
    id: "rejects",
    label: "Suggested rejects",
    filter: unmarked("(issue or dup)"),
    action: "reject",
    indent: false,
    empty: "No suggested rejects left to look at.",
  },
  ...(
    [
      ["soft", "Soft", "soft"],
      ["dark", "Too dark", "dark"],
      ["bright", "Too bright", "bright"],
      ["noisy", "Noisy", "noisy"],
    ] as const
  ).map(
    ([id, label, word]): Bucket => ({
      id,
      label,
      filter: unmarked(`issue:${word}`),
      action: "reject",
      indent: true,
      empty: `No ${label.toLowerCase()} photos left to look at.`,
    }),
  ),
  {
    id: "extras",
    label: "Extra burst shots",
    filter: unmarked("dup"),
    action: "reject",
    indent: true,
    empty: "No extra burst shots left to look at.",
  },
  {
    id: "picks",
    label: "Suggested picks",
    filter: unmarked("checked and not issue and not dup"),
    action: "pick",
    indent: false,
    empty: "No clean, unmarked photos left. Picked photos are in All photos.",
  },
  {
    id: "bursts",
    label: "Bursts",
    filter: "burst",
    action: null,
    indent: false,
    empty: "No bursts: no two photos of the same moment look alike.",
  },
  {
    id: "waiting",
    label: "Not checked yet",
    filter: "not checked",
    action: null,
    indent: false,
    empty: "Every photo is checked.",
  },
];

export function bucketById(id: BucketId): Bucket {
  return BUCKETS.find((b) => b.id === id) ?? (BUCKETS[0] as Bucket);
}

/** The `n` best-scored photos of a list, best first; equal scores keep the list's order.
 * Photos not checked yet are never chosen. */
export function bestByScore(list: PhotoColumns, n: number): number[] {
  const order = list.ids
    .map((id, i) => ({ id, i, score: list.score[i] ?? NOT_CHECKED }))
    .filter((p) => p.score !== NOT_CHECKED);
  order.sort((a, b) => b.score - a.score || a.i - b.i);
  return order.slice(0, Math.max(0, Math.floor(n))).map((p) => p.id);
}

/** Plain words for a photo's issues, for the info panel. */
export function reasonWords(issues: number): string[] {
  const words: string[] = [];
  if (issues & ISSUE.soft) words.push("Soft focus");
  if (issues & ISSUE.dark) words.push("Too dark");
  if (issues & ISSUE.bright) words.push("Too bright");
  if (issues & ISSUE.noisy) words.push("Noisy");
  if (issues & ISSUE.dup) words.push("Extra shot of a burst");
  return words;
}

/** The one word a small tile has room for: the first issue, or null. */
export function tileReason(issues: number): string | null {
  if (issues & ISSUE.soft) return "Soft";
  if (issues & ISSUE.dark) return "Dark";
  if (issues & ISSUE.bright) return "Bright";
  if (issues & ISSUE.noisy) return "Noisy";
  if (issues & ISSUE.dup) return "Extra";
  return null;
}

/** "Reject these 23" or "Pick the best 40". */
export function actionLabel(action: "reject" | "pick", n: number): string {
  if (action === "reject") return n === 1 ? "Reject this photo" : `Reject these ${n}`;
  return n === 1 ? "Pick the best photo" : `Pick the best ${n}`;
}

/** What the action did, for the message over the photos when nothing was done. */
export function nothingTo(action: "reject" | "pick"): string {
  return action === "reject" ? "No photos to reject here." : "No checked photos to pick here.";
}

/** The palette's Cull commands, offered while a project is open. */
export function buildCullCommands(open: (bucket: BucketId) => void): PaletteCommand[] {
  const cmd = (bucket: BucketId, label: string, keywords: string[]): PaletteCommand => ({
    id: `cull.${bucket}`,
    group: "Photos",
    label,
    keywords,
    run: () => open(bucket),
  });
  return [
    cmd("rejects", "Cull: suggested rejects", ["blurry", "soft", "dark", "bright", "noisy"]),
    cmd("picks", "Cull: suggested picks", ["best", "score", "keepers"]),
    cmd("extras", "Cull: extra burst shots", ["duplicates", "near-duplicate", "burst"]),
  ];
}
