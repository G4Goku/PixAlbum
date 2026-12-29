import type { ShareView } from "@pixalbum/bindings";
import { useState } from "react";
import { errorMessage } from "../../lib/app";
import { useShare } from "../../store/share";

/** The QR code: black squares on white, as phone cameras read best. */
function QrCode({ qr }: { qr: ShareView["qr"] }) {
  return (
    <svg
      viewBox={`0 0 ${qr.size} ${qr.size}`}
      role="img"
      aria-label="QR code for the proof's link"
      className="size-42 shrink-0 rounded-md"
      shapeRendering="crispEdges"
    >
      <rect width={qr.size} height={qr.size} fill="#fff" />
      <path d={qr.path} fill="#000" />
    </svg>
  );
}

/**
 * The proof shared on the studio's network: its QR code and link for a phone or tablet, and
 * Stop sharing. Comments the client sends come straight into the album.
 */
export function ShareCard({ view }: { view: ShareView }) {
  const stop = useShare((s) => s.stop);
  const busy = useShare((s) => s.busy);
  const [copied, setCopied] = useState<string | null>(null);

  const copy = () => {
    navigator.clipboard
      .writeText(view.url)
      .then(() => setCopied("Link copied."))
      .catch((err: unknown) => setCopied(`Could not copy: ${errorMessage(err)}`));
  };

  return (
    <div className="mt-4 flex flex-wrap items-start gap-4 border-line border-t pt-4">
      <QrCode qr={view.qr} />
      <div className="min-w-0 flex-1 basis-56">
        <p className="flex items-center gap-2 text-sm">
          <span aria-hidden="true" className="size-2 rounded-full bg-gold" />
          Sharing proof {view.round} on this network
        </p>
        <p className="mt-1 select-text break-all text-mist text-xs">{view.url}</p>
        <p className="mt-2 max-w-[30rem] text-dim text-xs leading-relaxed">
          Phones and tablets on the studio's Wi-Fi open this. Comments come straight in. If Windows
          asks, allow PixAlbum on private networks.
        </p>
        <div className="mt-3 flex items-center gap-2">
          <button
            type="button"
            onClick={copy}
            className="rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45"
          >
            Copy link
          </button>
          <button
            type="button"
            onClick={() => void stop()}
            disabled={busy}
            className="rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45 disabled:opacity-40"
          >
            Stop sharing
          </button>
          {copied && (
            <span aria-live="polite" className="text-dim text-xs">
              {copied}
            </span>
          )}
        </div>
      </div>
    </div>
  );
}
