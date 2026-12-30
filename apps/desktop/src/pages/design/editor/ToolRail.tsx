import { Circle, Hand, Image, MousePointer2, Slash, Square, Type, ZoomIn } from "lucide-react";
import type { ComponentType } from "react";
import type { Tool } from "../../../lib/editor/create";
import { actualSize, useEditor } from "../../../store/editor";
import { useElements } from "../../../store/elements";

/** The tools, their keys and their icons, in rail order. */
export const TOOLS: {
  tool: Tool;
  name: string;
  key: string;
  Icon: ComponentType<{ className?: string }>;
}[] = [
  { tool: "select", name: "Select", key: "V", Icon: MousePointer2 },
  { tool: "frame", name: "Photo frame", key: "K", Icon: Image },
  { tool: "text", name: "Text", key: "T", Icon: Type },
  { tool: "rect", name: "Rectangle", key: "R", Icon: Square },
  { tool: "ellipse", name: "Ellipse", key: "E", Icon: Circle },
  { tool: "line", name: "Line", key: "L", Icon: Slash },
  { tool: "hand", name: "Hand", key: "H", Icon: Hand },
  { tool: "zoom", name: "Zoom", key: "Z", Icon: ZoomIn },
];

/** What the view tools do beyond a click, for their tooltips; as in Photoshop. */
const MORE: Partial<Record<Tool, { hint: string; twice: () => void }>> = {
  hand: {
    hint: ": drag to move around. Double-click to fit the spread",
    twice: () => useEditor.getState().setView(null),
  },
  zoom: { hint: ": click in, Alt+click out. Double-click for 100 %", twice: actualSize },
};

/** Floating over the canvas's top-left corner: pick a tool, then drag or click on the spread. The view
 * tools come last. */
export function ToolRail() {
  const tool = useElements((s) => s.tool);
  const setTool = useElements((s) => s.setTool);
  return (
    <div
      role="toolbar"
      aria-label="Tools"
      aria-orientation="vertical"
      onPointerDown={(e) => e.stopPropagation()}
      className="absolute top-3 left-3 z-10 flex flex-col gap-0.5 rounded-xl border border-line bg-canvas/95 p-1 shadow-lg"
    >
      {TOOLS.map(({ tool: t, name, key, Icon }) => (
        <button
          key={t}
          type="button"
          aria-pressed={tool === t}
          aria-label={name}
          title={`${name} (${key})${MORE[t]?.hint ?? ""}`}
          onClick={() => setTool(t)}
          onDoubleClick={MORE[t]?.twice}
          className={`rounded-lg p-2 ${t === "hand" ? "mt-1.5" : ""} ${
            tool === t ? "bg-raised text-gold" : "text-mist hover:bg-raised hover:text-ink"
          }`}
        >
          <Icon className="size-4" aria-hidden="true" />
        </button>
      ))}
    </div>
  );
}
