// The proof page's wiring: start() runs the rules of flipbook.js on the page. PixAlbum puts
// both files in one inline script and drops this import.
import {
  changesLine,
  commentsFile,
  emptyState,
  fileName,
  MAX_NAME,
  MAX_TEXT,
  newId,
  pageKey,
  pinFromPoint,
  readSaved,
  STORE_PREFIX,
  sendWords,
  sinceLabel,
  tally,
} from "./flipbook.js";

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
  const words = sendWords(data);
  let sent = false;

  $("studio").textContent = data.studio ?? "";
  $("album").textContent = data.albumName;
  const made = new Date(data.atMs).toLocaleDateString(undefined, {
    day: "numeric",
    month: "long",
    year: "numeric",
  });
  $("round").textContent = `Proof ${data.round}, ${made}.${changesLine(data)} ${words.hint}`;
  $("save").textContent = words.button;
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
    saved.textContent = text ?? (unsaved ? words.unsaved : "");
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
    if (data.share) {
      send(file);
      return;
    }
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

  // On the studio's network the comments go straight in, to the page's own `comments`.
  async function send(file) {
    if (sent && !unsaved) {
      status("Nothing new to send.");
      return;
    }
    $("save").disabled = true;
    try {
      const res = await fetch("comments", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(file),
      });
      if (!res.ok) {
        status((await res.text()) || words.offline, true);
        return;
      }
      sent = true;
      unsaved = false;
      const time = new Date().toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
      status(`Sent to ${studio} at ${time}.`);
    } catch {
      status(words.offline, true);
    } finally {
      $("save").disabled = false;
    }
  }

  const asked = Number.parseInt(location.hash.slice(1), 10);
  show(Number.isFinite(asked) ? asked - 1 : 0);
  status();
}

if (typeof document !== "undefined") start();
