import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { FINISHES, finishOf, withFinish } from "../../../lib/editor/ornaments";
import { changeSelected } from "../../../store/style";
import { CHIP } from "./MaskSection";

/** How shapes are painted: flat colour, or gold, rose gold or silver foil. */
export function FoilField({ chosen, locked }: { chosen: readonly Element[]; locked: boolean }) {
  const shapes = chosen.filter((e) => e.kind === "shape");
  const first = shapes[0];
  if (!first) return null;
  const finish = finishOf(first);
  return (
    <fieldset className="mt-3">
      <legend className="text-mist text-xs">Finish</legend>
      <div className="mt-1 grid grid-cols-2 gap-0.5">
        {FINISHES.map((f) => (
          <button
            key={f.finish}
            type="button"
            disabled={locked}
            aria-pressed={finish === f.finish}
            onClick={() =>
              void changeSelected(
                withFinish(f.finish),
                f.finish === "colour"
                  ? "Made it flat colour"
                  : `Made it ${f.name.toLowerCase()} foil`,
              )
            }
            className={CHIP}
          >
            {f.name}
          </button>
        ))}
      </div>
    </fieldset>
  );
}
