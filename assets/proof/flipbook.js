// PixAlbum proof flipbook. The client's comments and approvals stay in this browser
// (localStorage, by proof) until they save the comments file and send it to the studio.
// The functions exported here hold the rules; start() wires them to the page.

export const STORE_PREFIX = "pixalbum-proof-";
const MAX_TEXT = 4000;
const MAX_NAME = 120;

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

export function newId() {
  return `c${Date.now().toString(36)}${Math.random().toString(36).slice(2, 7)}`;
}

function start() {
  const $ = (id) => document.getElementById(id);
  const data = JSON.parse($("proof").textContent);
  const storeKey = STORE_PREFIX + data.proof;
  let state = emptyState();
  try {
    state = readSaved(localStorage.getItem(storeKey) ?? "", data);
  } catch {
    // Storage can be off for pages opened from disk; the page still works until it is closed.
  }
  let current = 0;
  let pinning = false;
  let pending = null;
  let editing = null;
  let lit = null;
  let unsaved = false;

  const notes = (i) => {
    const key = pageKey(data.pages[i]);
    state.pages[key] ??= { verdict: null, comments: [] };
    return state.pages[key];
  };
  const keep = () => {
    unsaved = true;
    try {
      localStorage.setItem(storeKey, JSON.stringify({ proof: data.proof, ...state }));
    } catch {
      // See above.
    }
    status();
  };
  const studio = data.studio || "the studio";

  $("studio").textContent = data.studio ?? "";
  $("album").textContent = data.albumName;
  const made = new Date(data.atMs).toLocaleDateString(undefined, {
    day: "numeric",
    month: "long",
    year: "numeric",
  });
  $("round").textContent =
    `Proof ${data.round}, ${made}.${changesLine(data)} Comment on any spread, then save your comments and send the file to ${studio}.`;
  $("client").value = state.client;

  const strip = $("strip");
  const thumbs = data.pages.map((page, i) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "thumb";
    b.title = [page.label, sinceLabel(data, page)].filter(Boolean).join(": ");
    if (sinceLabel(data, page)) b.classList.add("since");
    const img = document.createElement("img");
    img.src = page.file;
    img.alt = page.label;
    img.loading = "lazy";
    img.width = Math.round((page.width / page.height) * 54);
    img.height = 54;
    const mark = document.createElement("span");
    const count = document.createElement("span");
    b.append(img, mark, count);
    b.addEventListener("click", () => show(i));
    strip.append(b);
    return { b, mark, count };
  });

  function show(i) {
    current = Math.max(0, Math.min(data.pages.length - 1, i));
    pinning = false;
    pending = null;
    editing = null;
    lit = null;
    $("text").value = "";
    const page = data.pages[current];
    const img = $("spread");
    img.src = page.file;
    img.width = page.width;
    img.height = page.height;
    img.alt = page.label;
    $("pageLabel").textContent = page.label;
    $("pageSince").textContent = sinceLabel(data, page);
    $("pageSince").hidden = !sinceLabel(data, page);
    $("pageCount").textContent = `${current + 1} of ${data.pages.length}`;
    $("prev").disabled = current === 0;
    $("next").disabled = current === data.pages.length - 1;
    thumbs.forEach((t, j) => {
      t.b.setAttribute("aria-current", String(j === current));
    });
    thumbs[current].b.scrollIntoView({ block: "nearest", inline: "nearest" });
    history.replaceState(null, "", `#${current + 1}`);
    draw();
  }

  function draw() {
    const page = notes(current);
    for (const input of document.querySelectorAll('input[name="verdict"]')) {
      input.checked = input.value === page.verdict;
    }
    const list = $("comments");
    const pins = $("pins");
    list.replaceChildren();
    pins.replaceChildren();
    page.comments.forEach((c, n) => {
      const li = document.createElement("li");
      li.className = `comment${lit === c.id ? " lit" : ""}`;
      const num = document.createElement("span");
      num.className = "n";
      num.textContent = `${n + 1}`;
      num.title = c.pin ? "Pinned on the spread" : "On the whole spread";
      const text = document.createElement("span");
      text.className = "text";
      text.textContent = c.text;
      const tools = document.createElement("span");
      tools.className = "tools";
      tools.append(
        tool("Edit", () => {
          editing = c.id;
          $("text").value = c.text;
          $("text").focus();
          formText();
        }),
        tool("Delete", () => {
          if (!confirm("Delete this comment?")) return;
          page.comments = page.comments.filter((x) => x.id !== c.id);
          keep();
          draw();
        }),
      );
      li.append(num, text, tools);
      list.append(li);
      if (c.pin) pins.append(pinButton(c.pin, `${n + 1}`, c.id));
    });
    if (pending) pins.append(pinButton(pending, "+", null));
    $("stage").classList.toggle("pinning", pinning);
    $("pinHint").hidden = !pinning;
    formText();
    marks();
  }

  function tool(label, run) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = label;
    b.addEventListener("click", run);
    return b;
  }

  function pinButton([x, y], label, id) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `pin${id === null ? " pending" : ""}${lit === id && id ? " lit" : ""}`;
    b.style.left = `${x * 100}%`;
    b.style.top = `${y * 100}%`;
    b.textContent = label;
    b.setAttribute("aria-label", id === null ? "New pin" : `Comment ${label}`);
    if (id) {
      b.addEventListener("click", (e) => {
        e.stopPropagation();
        lit = lit === id ? null : id;
        draw();
      });
    }
    return b;
  }

  function formText() {
    $("add").textContent = editing ? "Save change" : "Add comment";
    $("pin").textContent = pinning ? "Cancel pin" : pending ? "Move the pin" : "Pin to a spot";
    $("pending").hidden = !pending;
    $("pending").textContent = "This comment will be pinned where you clicked.";
  }

  function marks() {
    data.pages.forEach((page, i) => {
      const n = state.pages[pageKey(page)];
      thumbs[i].mark.className = `mark${n?.verdict ? ` ${n.verdict}` : ""}`;
      const count = n?.comments.length ?? 0;
      thumbs[i].count.className = count ? "notes-n" : "";
      thumbs[i].count.textContent = count ? String(count) : "";
    });
    const t = tally(data, state);
    const open = t.pages - t.approved;
    $("tally").textContent =
      state.album === "approved"
        ? `You approved the album. ${t.comments} comment${t.comments === 1 ? "" : "s"}.`
        : `${t.approved} of ${t.pages} approved, ${t.changes} need${t.changes === 1 ? "s" : ""} changes, ${t.comments} comment${t.comments === 1 ? "" : "s"}.${open ? "" : " Ready to approve the album."}`;
    const approve = $("approve");
    approve.textContent =
      state.album === "approved" ? "Album approved (undo)" : "Approve the album";
    approve.classList.toggle("done", state.album === "approved");
  }

  function status(text, warn = false) {
    const saved = $("saved");
    saved.textContent = text ?? (unsaved ? "Changes not saved to a file yet." : "");
    saved.classList.toggle("warn", warn);
  }

  document.querySelectorAll('input[name="verdict"]').forEach((input) => {
    input.addEventListener("change", () => {
      notes(current).verdict = input.value;
      keep();
      marks();
    });
  });

  $("form").addEventListener("submit", (e) => {
    e.preventDefault();
    const text = $("text").value.trim().slice(0, MAX_TEXT);
    if (!text) return;
    const page = notes(current);
    if (editing) {
      const c = page.comments.find((x) => x.id === editing);
      if (c) c.text = text;
      if (c && pending) c.pin = pending;
    } else {
      page.comments.push({ id: newId(), text, pin: pending, at: new Date().toISOString() });
    }
    editing = null;
    pending = null;
    $("text").value = "";
    keep();
    draw();
  });

  $("pin").addEventListener("click", () => {
    pinning = !pinning;
    draw();
  });

  $("frame").addEventListener("click", (e) => {
    if (!pinning) return;
    pending = pinFromPoint($("spread").getBoundingClientRect(), e.clientX, e.clientY);
    pinning = false;
    draw();
    $("text").focus();
  });

  $("prev").addEventListener("click", () => show(current - 1));
  $("next").addEventListener("click", () => show(current + 1));

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      pinning = false;
      pending = null;
      editing = null;
      draw();
      return;
    }
    const typing = e.target instanceof HTMLElement && e.target.closest("input, textarea");
    if (typing || e.altKey || e.ctrlKey || e.metaKey) return;
    if (e.key === "ArrowLeft") show(current - 1);
    if (e.key === "ArrowRight") show(current + 1);
  });

  let swipe = null;
  $("stage").addEventListener("pointerdown", (e) => {
    if (!pinning && e.pointerType !== "mouse") swipe = [e.clientX, e.clientY];
  });
  $("stage").addEventListener("pointerup", (e) => {
    if (!swipe) return;
    const [dx, dy] = [e.clientX - swipe[0], e.clientY - swipe[1]];
    swipe = null;
    if (Math.abs(dx) > 60 && Math.abs(dx) > Math.abs(dy) * 1.5) show(current + (dx < 0 ? 1 : -1));
  });

  $("client").addEventListener("input", () => {
    state.client = $("client").value.slice(0, MAX_NAME);
    keep();
  });

  $("approve").addEventListener("click", () => {
    if (state.album === "approved") {
      state.album = null;
      state.albumAt = null;
    } else {
      const t = tally(data, state);
      const open = t.pages - t.approved;
      const ask = `${open} of ${t.pages} spreads are not approved yet. Approve the album anyway?`;
      if (open > 0 && !confirm(ask)) return;
      state.album = "approved";
      state.albumAt = new Date().toISOString();
    }
    keep();
    marks();
  });

  $("save").addEventListener("click", () => {
    if (!state.client.trim()) {
      status("Add your name first, so the studio knows who wrote these.", true);
      $("client").focus();
      return;
    }
    const file = commentsFile(data, state, new Date().toISOString());
    const blob = new Blob([JSON.stringify(file, null, 2)], { type: "application/json" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = fileName(data.albumName, data.round);
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
    unsaved = false;
    status(`Saved "${a.download}" to your downloads. Send that file to ${studio}.`);
  });

  const asked = Number.parseInt(location.hash.slice(1), 10);
  show(Number.isFinite(asked) ? asked - 1 : 0);
  status();
}

if (typeof document !== "undefined") start();
