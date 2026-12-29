// Types for flipbook.js, for the desktop app's tests.

export interface FlipbookPage {
  spread: number | null;
  label: string;
  file: string;
  width: number;
  height: number;
  /** What happened to the page since the previous proof. */
  since?: "changed" | "new";
}

export interface FlipbookData {
  proof: string;
  album: string;
  albumName: string;
  studio: string | null;
  round: number;
  atMs: number;
  commentsVersion: number;
  /** The proof before this one. */
  previous?: number;
  /** Served on the studio's network: comments are sent, not saved to a file. */
  share?: boolean;
  pages: FlipbookPage[];
}

export interface Comment {
  id: string;
  text: string;
  pin: [number, number] | null;
  at: string;
}

export interface PageNotes {
  verdict: "approved" | "changes" | null;
  comments: Comment[];
}

export interface State {
  client: string;
  album: "approved" | null;
  albumAt: string | null;
  pages: Record<string, PageNotes>;
}

export const STORE_PREFIX: string;
export const MAX_TEXT: number;
export const MAX_NAME: number;
export function pageKey(page: Pick<FlipbookPage, "spread">): string;
export function emptyState(): State;
export function clampPin(x: number, y: number): [number, number];
export function pinFromPoint(
  rect: { left: number; top: number; width: number; height: number },
  clientX: number,
  clientY: number,
): [number, number];
export function readSaved(text: string, data: FlipbookData): State;
export function commentsFile(
  data: FlipbookData,
  state: State,
  savedAt: string,
): {
  pixalbumComments: number;
  proof: string;
  album: string;
  albumName: string;
  round: number;
  client: string;
  savedAt: string;
  albumVerdict: "approved" | null;
  albumAt: string | null;
  spreads: {
    spread: number | null;
    label: string;
    verdict: PageNotes["verdict"];
    comments: Comment[];
  }[];
};
export function fileName(albumName: string, round: number): string;
export function tally(
  data: FlipbookData,
  state: State,
): { pages: number; approved: number; changes: number; comments: number };
export function sinceLabel(data: FlipbookData, page: FlipbookPage): string;
export function changesLine(data: FlipbookData): string;
export function sendWords(data: Pick<FlipbookData, "studio" | "share">): {
  button: string;
  hint: string;
  unsaved: string;
  offline: string;
};
export function newId(): string;
