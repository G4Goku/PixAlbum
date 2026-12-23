import { type CameraInfo_Serialize as CameraInfo, commands } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { Dialog } from "../../components/Dialog";
import { errorMessage, inApp } from "../../lib/app";
import { formatShift, MAX_SHIFT, parseShift } from "../../lib/timeShift";
import { useUi } from "../../store/ui";
import { MatchMoment } from "./MatchMoment";

/** Line up the clocks of the cameras in the project. */
export function CameraTimesDialog() {
  const open = useUi((s) => s.libraryDialog === "cameras");
  return (
    <Dialog
      open={open}
      onClose={() => useUi.getState().setLibraryDialog(null)}
      title="Camera times"
      width="w-[min(42rem,94vw)]"
    >
      <CameraTimes />
    </Dialog>
  );
}

function CameraTimes() {
  const [cameras, setCameras] = useState<CameraInfo[] | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const reload = () => {
    if (!inApp) return;
    commands
      .camerasList()
      .then(setCameras)
      .catch((err: unknown) => setError(errorMessage(err)));
  };
  useEffect(reload, []);

  const report = (text: string) => {
    setError(null);
    setMessage(text);
  };

  return (
    <div className="flex flex-col gap-5 px-5 py-5">
      <p className="text-dim text-sm">
        Camera clocks often disagree by a few minutes, or by hours after a time-zone change. Shift a
        camera so photos from every camera sort together. The photos themselves are not changed.
      </p>

      {cameras?.length === 0 && (
        <p className="text-mist text-sm">
          None of these photos say which camera took them, so there is nothing to line up.
        </p>
      )}
      {cameras && cameras.length > 0 && (
        <table className="w-full text-sm">
          <thead>
            <tr className="text-left text-dim text-xs">
              <th className="pb-1.5 font-normal">Camera</th>
              <th className="pb-1.5 font-normal">Photos taken</th>
              <th className="pb-1.5 font-normal">Shift</th>
            </tr>
          </thead>
          <tbody>
            {cameras.map((c) => (
              <CameraRow
                key={c.key}
                camera={c}
                onSaved={(next, text) => {
                  setCameras(next);
                  report(text);
                }}
                onError={setError}
              />
            ))}
          </tbody>
        </table>
      )}

      {cameras && cameras.length > 1 && (
        <MatchMoment
          onApplied={(text) => {
            reload();
            report(text);
          }}
        />
      )}

      {message && (
        <p role="status" className="text-mist text-sm">
          {message}
        </p>
      )}
      {error && (
        <p role="alert" className="text-ember text-sm">
          {error}
        </p>
      )}
    </div>
  );
}

function CameraRow({
  camera,
  onSaved,
  onError,
}: {
  camera: CameraInfo;
  onSaved: (cameras: CameraInfo[], message: string) => void;
  onError: (message: string) => void;
}) {
  const [text, setText] = useState(formatShift(camera.offsetS));
  useEffect(() => setText(formatShift(camera.offsetS)), [camera.offsetS]);

  const save = (seconds: number) => {
    if (seconds === camera.offsetS) return;
    commands
      .cameraSetOffset(camera.key, seconds)
      .then((next) => {
        const change = formatShift(seconds - camera.offsetS);
        onSaved(next, `Shifted ${camera.name} by ${change} (${photos(camera.photos)})`);
      })
      .catch((err: unknown) => onError(errorMessage(err)));
  };

  const commit = () => {
    const seconds = parseShift(text);
    if (seconds === null || Math.abs(seconds) > MAX_SHIFT) {
      onError(`"${text}" is not a shift. Write it as h:mm:ss, for example -0:03:12 or +8:00:00.`);
      return;
    }
    setText(formatShift(seconds));
    save(seconds);
  };

  return (
    <tr className="border-line border-t">
      <td className="py-2 pr-3 text-ink">{camera.name}</td>
      <td className="py-2 pr-3 text-mist tabular-nums">
        {photos(camera.photos)}
        <span className="block text-dim text-xs">{timeRange(camera.first, camera.last)}</span>
      </td>
      <td className="py-2">
        <div className="flex items-center gap-2">
          <input
            value={text}
            onChange={(e) => setText(e.target.value)}
            onBlur={commit}
            onKeyDown={(e) => {
              if (e.key === "Enter") commit();
            }}
            aria-label={`Shift for ${camera.name}`}
            spellCheck={false}
            className="w-28 rounded-md border border-line bg-canvas px-2 py-1 text-ink tabular-nums focus:border-gold focus:outline-none"
          />
          {camera.offsetS !== 0 && (
            <button
              type="button"
              onClick={() => save(0)}
              className="rounded-md px-2 py-1 text-dim text-xs hover:bg-line/60 hover:text-ink"
            >
              Reset
            </button>
          )}
        </div>
      </td>
    </tr>
  );
}

function photos(n: number): string {
  return n === 1 ? "1 photo" : `${n} photos`;
}

/** "2026-12-20 16:30 – 18:45", or both dates when they differ. */
export function timeRange(first: string | null, last: string | null): string {
  if (!first || !last) return "No capture times";
  const [d1, t1] = first.split(" ");
  const [d2, t2] = last.split(" ");
  const short = (t: string | undefined) => (t ?? "").slice(0, 5);
  return d1 === d2
    ? `${d1} ${short(t1)} – ${short(t2)}`
    : `${d1} ${short(t1)} – ${d2} ${short(t2)}`;
}
