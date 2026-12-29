import { commands } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { errorMessage, inApp } from "../lib/app";
import { changeSettings } from "../lib/settings";

/**
 * The XMP write-back setting. Off: PixAlbum never writes into photo folders. On: ratings, rejects
 * and labels go to `.xmp` sidecars next to the photos.
 */
export function XmpSetting({ open }: { open: boolean }) {
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open || !inApp) return;
    let stale = false;
    commands
      .settingsGet()
      .then((s) => {
        if (!stale) setOn(s.xmpWriteBack);
      })
      .catch((err: unknown) => {
        if (!stale) setError(errorMessage(err));
      });
    return () => {
      stale = true;
    };
  }, [open]);

  const change = (next: boolean) => {
    setError(null);
    setOn(next);
    changeSettings({ xmpWriteBack: next }).catch((err: unknown) => {
      setOn(!next);
      setError(errorMessage(err));
    });
  };

  return (
    <section>
      <h3 className="font-medium text-sm">Photo folders</h3>
      <label className="mt-2 flex items-start gap-2.5">
        <input
          type="checkbox"
          checked={on ?? false}
          disabled={on === null}
          onChange={(e) => change(e.target.checked)}
          className="mt-0.5 size-4 accent-gold"
        />
        <span className="text-mist text-sm">Write ratings and labels to XMP sidecar files</span>
      </label>
      <p className="mt-1.5 pl-6.5 text-dim text-xs">
        {on
          ? "Ratings, rejects and labels are saved to an .xmp file next to each photo, created if missing, so other apps can read them. Picks stay in PixAlbum. Photos themselves are never changed."
          : "PixAlbum keeps marks in the project and never writes into your photo folders."}
      </p>
      {error && (
        <p role="alert" className="mt-1.5 pl-6.5 text-ember text-xs">
          {error}
        </p>
      )}
    </section>
  );
}
