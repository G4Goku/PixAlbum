import { faceStyle, MM_PER_PT, num, resolveFamily } from "@pixalbum/renderer";
import { useEffect, useLayoutEffect, useRef } from "react";
import { cssFilesFor, cssStack, loadCssFonts } from "../../../lib/editor/fonts";
import { rectOf, rotationOf } from "../../../lib/editor/geometry";
import { toScreen, type View } from "../../../lib/editor/viewport";
import { finishTextEdit, setTextDraft, useTextEdit } from "../../../store/textEdit";

const SELECT = "#F8B929";

/**
 * Typing into a text box: a text field laid over the box in the box's own font, size and
 * colour (CSS faces of the bundled files), turned with it. Esc, Ctrl+Enter or a click outside
 * saves; the canvas draws the text again when editing ends.
 */
export function TextEditor({ view }: { view: View }) {
  const element = useTextEdit((s) => s.element);
  const draft = useTextEdit((s) => s.draft);
  const field = useRef<HTMLTextAreaElement>(null);

  const font = element?.font ?? "";
  const weight = element?.weight ?? 400;
  const italic = Boolean(element?.italic);
  useEffect(() => {
    if (font) void loadCssFonts(cssFilesFor({ text: draft, font, weight, italic }));
  }, [draft, font, weight, italic]);

  // A new edit selects all of the box's text, ready to type over.
  useEffect(() => {
    if (!element) return;
    const f = field.current;
    f?.focus();
    f?.select();
  }, [element]);

  // The field grows with its text (the saved box grows to the canvas's own measure).
  // biome-ignore lint/correctness/useExhaustiveDependencies: measure again when text or zoom change
  useLayoutEffect(() => {
    const f = field.current;
    if (!f) return;
    f.style.height = "0px";
    f.style.height = `${f.scrollHeight}px`;
  }, [draft, view.zoom, element]);

  if (!element) return null;
  const r = rectOf(element);
  const z = view.zoom;
  const [x, y] = toScreen(view, r.x, r.y);
  const face = faceStyle(resolveFamily(element.font), weight, italic);
  const size = num(element.sizePt) * MM_PER_PT * z;
  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: keeps presses in the text field from reaching the canvas.
    <div
      className="absolute"
      onPointerDown={(e) => e.stopPropagation()}
      onDoubleClick={(e) => e.stopPropagation()}
      style={{
        left: x,
        top: y,
        width: r.w * z,
        minHeight: r.h * z,
        transform: `rotate(${rotationOf(element)}deg)`,
        transformOrigin: `${(r.w * z) / 2}px ${(r.h * z) / 2}px`,
        outline: `1px dashed ${SELECT}`,
      }}
    >
      <textarea
        ref={field}
        aria-label="Text"
        value={draft}
        rows={1}
        spellCheck={false}
        onChange={(e) => setTextDraft(e.target.value)}
        onBlur={() => void finishTextEdit()}
        onKeyDown={(e) => {
          if (e.key === "Escape" || (e.key === "Enter" && (e.ctrlKey || e.metaKey))) {
            e.preventDefault();
            e.stopPropagation();
            field.current?.blur();
          }
        }}
        className="block w-full resize-none overflow-hidden border-0 bg-transparent p-0 outline-none"
        style={{
          fontFamily: cssStack(element.font),
          fontSize: size,
          fontWeight: face.weight,
          fontStyle: face.italic ? "italic" : "normal",
          lineHeight: num(element.lineHeight, 1.2),
          letterSpacing: num(element.letterSpacing) * MM_PER_PT * z,
          color: element.color,
          textAlign: element.align,
          caretColor: SELECT,
          overflowWrap: "break-word",
          opacity: num(element.opacity, 1),
        }}
      />
    </div>
  );
}
