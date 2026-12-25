import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { BLENDS, blendOf, withBlend } from "../../../lib/editor/mask";
import { changeSelected } from "../../../store/style";
import { CHIP } from "./MaskSection";

/** How the selection mixes with what is under it: Normal, Multiply, Screen and so on. */
export function BlendField({ chosen, locked }: { chosen: readonly Element[]; locked: boolean }) {
  const first = chosen[0];
  if (!first) return null;
  const blend = blendOf(first);
  return (
    <fieldset className="mt-3">
      <legend className="text-mist text-xs">Blend</legend>
      <div className="mt-1 grid grid-cols-2 gap-0.5">
        {BLENDS.map((b) => (
          <button
            key={b.id}
            type="button"
            disabled={locked}
            aria-pressed={blend === b.id}
            onClick={() =>
              void changeSelected(
                withBlend(b.id),
                b.id === "normal" ? "Blended normally" : `Blended with ${b.name.toLowerCase()}`,
              )
            }
            className={CHIP}
          >
            {b.name}
          </button>
        ))}
      </div>
    </fieldset>
  );
}
