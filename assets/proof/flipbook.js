// PixAlbum proof flipbook. The client's comments and approvals stay in this browser
// (localStorage, by proof) until they save the comments file and send it to the studio, or,
// on the studio's network, send them straight in. The functions here hold the rules;
// flipbook-page.js wires them to the page, and PixAlbum joins the two into one script.

export const STORE_PREFIX = "pixalbum-proof-";
export const MAX_TEXT = 4000;
export const MAX_NAME = 120;

/** The key a page's notes are kept under: its spread id, or "cover". */
export function pageKey(page) {
  return page.spread === null || page.spread === undefined ? "cover" : String(page.spread);
}

export function emptyState() {
  return { client: "", album: null, albumAt: null, pages: {} };
}

/** A pin's place as fractions of the spread, from 0 to 1, to four decimals. */
export function clampPin(x, y) {
  const c = (v) => Math.round(Math.min(1, Math.max(0, Number.isFinite(v) ? v : 0)) * 1e4) / 1e4;
  return [c(x), c(y)];
}

/** The pin for a click at (clientX, clientY) on an image shown in `rect`. */
export function pinFromPoint(rect, clientX, clientY) {
  return clampPin((clientX - rect.left) / rect.width, (clientY - rect.top) / rect.height);
}

/** What this browser kept for the proof, checked; anything that does not fit is dropped. */
export function readSaved(text, data) {
  let saved;
  try {
    saved = JSON.parse(text);
  } catch {
    return emptyState();
  }
  const state = emptyState();
  if (!saved || saved.proof !== data.proof || typeof saved.pages !== "object" || !saved.pages) {
    return state;
  }
  const keys = new Set(data.pages.map(pageKey));
  state.client = typeof saved.client === "string" ? saved.client.slice(0, MAX_NAME) : "";
  if (saved.album === "approved") {
    state.album = "approved";
    state.albumAt = typeof saved.albumAt === "string" ? saved.albumAt : null;
  }
  for (const [key, page] of Object.entries(saved.pages)) {
    if (!keys.has(key) || !page || typeof page !== "object") continue;
    const verdict = page.verdict === "approved" || page.verdict === "changes" ? page.verdict : null;
    const comments = (Array.isArray(page.comments) ? page.comments : [])
      .filter((c) => c && typeof c.text === "string" && c.text.trim() !== "")
      .map((c) => ({
        id: String(c.id ?? newId()),
        text: c.text.slice(0, MAX_TEXT),
        pin: Array.isArray(c.pin) && c.pin.length === 2 ? clampPin(c.pin[0], c.pin[1]) : null,
        at: typeof c.at === "string" ? c.at : "",
      }));
    state.pages[key] = { verdict, comments };
  }
  return state;
}

/** The comments file the studio imports. */
export function commentsFile(data, state, savedAt) {
  return {
    pixalbumComments: data.commentsVersion,
    proof: data.proof,
    album: data.album,
    albumName: data.albumName,
    round: data.round,
    client: state.client.trim(),
    savedAt,
    albumVerdict: state.album,
    albumAt: state.albumAt,
    spreads: data.pages.map((page) => {
      const notes = state.pages[pageKey(page)] ?? { verdict: null, comments: [] };
      return {
        spread: page.spread ?? null,
        label: page.label,
        verdict: notes.verdict,
        comments: notes.comments.map((c) => ({ id: c.id, text: c.text, pin: c.pin, at: c.at })),
      };
    }),
  };
}

/** "Asha & Rahul comments 2.json", with characters file systems refuse replaced. */
export function fileName(albumName, round) {
  const refused = (ch) => ch.charCodeAt(0) < 32 || '<>:"/\\|?*'.includes(ch);
  const name = Array.from(String(albumName), (ch) => (refused(ch) ? "_" : ch))
    .join("")
    .trim()
    .replace(/[. ]+$/, "");
  return `${name || "Album"} comments ${round}.json`;
}

/** Counts across the proof's pages. */
export function tally(data, state) {
  const out = { pages: data.pages.length, approved: 0, changes: 0, comments: 0 };
  for (const page of data.pages) {
    const notes = state.pages[pageKey(page)];
    if (!notes) continue;
    if (notes.verdict === "approved") out.approved += 1;
    if (notes.verdict === "changes") out.changes += 1;
    out.comments += notes.comments.length;
  }
  return out;
}

/** "Changed since proof 1", "New since proof 1", or "" when the page is as it was. */
export function sinceLabel(data, page) {
  if (!data.previous || !page.since) return "";
  return `${page.since === "new" ? "New" : "Changed"} since proof ${data.previous}`;
}

/** " 2 spreads changed and 1 is new since proof 1." for the header, or "". */
export function changesLine(data) {
  const changed = data.pages.filter((p) => p.since === "changed").length;
  const added = data.pages.filter((p) => p.since === "new").length;
  if (!data.previous || changed + added === 0) return "";
  const parts = [];
  if (changed) parts.push(`${changed} ${changed === 1 ? "page" : "pages"} changed`);
  if (added) parts.push(`${added} ${added === 1 ? "is" : "are"} new`);
  return ` ${parts.join(" and ")} since proof ${data.previous}.`;
}

/** The words that change when the page is shared on the studio's network (`data.share`). */
export function sendWords(data) {
  const studio = data.studio || "the studio";
  return data.share
    ? {
        button: "Send to the studio",
        hint: `Comment on any spread, then send your comments to ${studio}.`,
        unsaved: "Changes not sent yet.",
        offline: "The studio's computer did not answer. Check you are on the studio's Wi-Fi.",
      }
    : {
        button: "Save comments",
        hint: `Comment on any spread, then save your comments and send the file to ${studio}.`,
        unsaved: "Changes not saved to a file yet.",
        offline: "",
      };
}

export function newId() {
  return `c${Date.now().toString(36)}${Math.random().toString(36).slice(2, 7)}`;
}
