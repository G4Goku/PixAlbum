import { commands } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { errorMessage, inApp } from "../lib/app";
import { changeSettings } from "../lib/settings";
import { useProofs } from "../store/proofs";

/** Longest studio name; the app checks the same. */
const MAX = 60;

/** The studio's name, shown in a corner of every client proof page. Saved when the field is left. */
export function StudioSetting({ open }: { open: boolean }) {
  const [name, setName] = useState<string | null>(null);
  const [saved, setSaved] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open || !inApp) return;
    let stale = false;
    commands
      .settingsGet()
      .then((s) => {
        if (stale) return;
        setName(s.studioName);
        setSaved(s.studioName);
      })
      .catch((err: unknown) => {
        if (!stale) setError(errorMessage(err));
      });
    return () => {
      stale = true;
    };
  }, [open]);

  const save = () => {
    if (name === null || name.trim() === saved) return;
    setError(null);
    changeSettings({ studioName: name })
      .then((s) => {
        setName(s.studioName);
        setSaved(s.studioName);
        useProofs.setState({ studio: s.studioName });
      })
      .catch((err: unknown) => setError(errorMessage(err)));
  };

  return (
    <section>
      <label htmlFor="studio-name" className="font-medium text-sm">
        Studio name
      </label>
      <p className="mt-0.5 text-dim text-xs">Shown on client proofs. Leave it empty for none.</p>
      <input
        id="studio-name"
        value={name ?? ""}
        disabled={name === null}
        maxLength={MAX}
        onChange={(e) => setName(e.target.value)}
        onBlur={save}
        onKeyDown={(e) => {
          if (e.key === "Enter") save();
        }}
        className="mt-2 w-full max-w-[22rem] rounded-lg border border-line bg-canvas px-3 py-1.5 text-sm focus:border-gold/70 focus:outline-none"
      />
      {error && (
        <p role="alert" className="mt-1.5 text-ember text-xs">
          {error}
        </p>
      )}
    </section>
  );
}
