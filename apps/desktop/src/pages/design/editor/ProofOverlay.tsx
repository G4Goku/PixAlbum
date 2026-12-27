import type { Preset_Serialize as Preset } from "@pixalbum/bindings";
import { spreadBox } from "@pixalbum/renderer";
import { useEffect } from "react";
import type { View } from "../../../lib/editor/viewport";
import { proofWidth } from "../../../lib/proof";
import { useAlbum } from "../../../store/album";
import { useEditor } from "../../../store/editor";
import { useElements } from "../../../store/elements";
import { useProof } from "../../../store/proof";

/**
 * Over the canvas while proofing: the spread as the export profile prints it, drawn by the
 * app at about the screen's resolution. It steps aside while an edit is being made (the canvas
 * shows the change) and comes back once the proof of the result is in.
 */
export function ProofOverlay({ preset, view, dpr }: { preset: Preset; view: View; dpr: number }) {
  const on = useProof((s) => s.on);
  const marks = useProof((s) => s.marks);
  const paper = useProof((s) => s.paper);
  const shown = useProof((s) => s.shown);
  const ask = useProof((s) => s.ask);
  const album = useAlbum((s) => s.view);
  const spread = useEditor((s) => s.spreadId);
  const editing = useElements((s) => s.preview !== null);
  // The proof is the whole sheet, bleed included.
  const box = spreadBox(preset);
  const w = box.w + 2 * box.bleed;
  const h = box.h + 2 * box.bleed;
  const width = proofWidth(w * view.zoom, dpr);

  useEffect(() => {
    if (on && album && spread !== null) ask({ spread, width, marks, paper, album });
  }, [on, album, spread, width, marks, paper, ask]);

  if (!on || !shown || shown.spread !== spread || editing) return null;
  return (
    <img
      src={shown.url}
      alt=""
      aria-hidden="true"
      draggable={false}
      className="pointer-events-none absolute max-w-none select-none"
      style={{
        left: view.x - box.bleed * view.zoom,
        top: view.y - box.bleed * view.zoom,
        width: w * view.zoom,
        height: h * view.zoom,
      }}
    />
  );
}
