import { useState } from "react";
import { Choice, Field } from "../../components/Choice";
import { parseRange, rangeText, spreadNumbers } from "../../lib/exportSettings";

/** Every spread, or some of them typed as numbers ("1-10, 12"). */
export function SpreadRange({
  label,
  chosen,
  spreadIds,
  designSelection,
  onChange,
}: {
  label: string;
  /** Spread ids; empty means every spread. */
  chosen: readonly number[];
  spreadIds: readonly number[];
  /** Spreads selected on the Design page. */
  designSelection: readonly number[];
  onChange: (ids: number[]) => void;
}) {
  const numbers = spreadNumbers(chosen, spreadIds);
  const some = chosen.length > 0 && numbers.length > 0;
  const [text, setText] = useState(some ? rangeText(numbers) : "");
  const [error, setError] = useState<string | null>(null);
  const selected = designSelection.filter((id) => spreadIds.includes(id));

  const use = (ids: readonly number[]) => {
    setText(rangeText(spreadNumbers(ids, spreadIds)));
    setError(null);
    onChange([...ids]);
  };
  const pick = (mode: "all" | "some") => {
    if (mode === "all") {
      setError(null);
      onChange([]);
    } else {
      use(selected.length > 0 ? selected : spreadIds.slice(0, 1));
    }
  };
  return (
    <>
      <Choice
        label={label}
        value={some ? "some" : "all"}
        options={[
          { value: "all", label: `All ${spreadIds.length}` },
          { value: "some", label: "Some" },
        ]}
        onChange={pick}
        disabled={spreadIds.length < 2}
      />
      {some && (
        <>
          <Field label="Numbers">
            <input
              aria-label={`${label}: spread numbers`}
              value={text}
              aria-invalid={error !== null}
              placeholder="1-10, 12"
              onChange={(e) => {
                setText(e.target.value);
                const parsed = parseRange(e.target.value, spreadIds);
                if ("error" in parsed) setError(parsed.error);
                else {
                  setError(null);
                  onChange(parsed.ids);
                }
              }}
              className="w-full rounded-lg border border-line bg-canvas px-2.5 py-1 text-ink text-sm outline-none focus:border-gold/70 disabled:opacity-40"
            />
          </Field>
          {error ? (
            <p className="pb-1.5 pl-[8.75rem] text-ember text-xs">{error}</p>
          ) : (
            selected.length > 0 && (
              <p className="pb-1.5 pl-[8.75rem]">
                <button type="button" onClick={() => use(selected)} className="text-gold text-xs">
                  Use the {selected.length} selected on the Design page
                </button>
              </p>
            )
          )}
        </>
      )}
    </>
  );
}
