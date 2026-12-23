import { commands, type McpInfo_Serialize as McpInfo } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { errorMessage, inApp } from "../lib/app";
import { maskToken } from "../lib/claudeCode";

/**
 * The connection to Claude Code: on or off, the command that adds PixAlbum to Claude Code, and a
 * new token. The server only listens on this computer and asks for the token on every call.
 */
export function ClaudeCodeSetting({ open }: { open: boolean }) {
  const [info, setInfo] = useState<McpInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!open || !inApp) return;
    let stale = false;
    commands
      .mcpInfo()
      .then((next) => {
        if (!stale) setInfo(next);
      })
      .catch((err: unknown) => {
        if (!stale) setError(errorMessage(err));
      });
    return () => {
      stale = true;
    };
  }, [open]);

  const apply = (call: () => Promise<McpInfo>) => {
    setError(null);
    setCopied(false);
    call()
      .then(setInfo)
      .catch((err: unknown) => setError(errorMessage(err)));
  };

  const copy = () => {
    if (!info) return;
    navigator.clipboard
      .writeText(info.command)
      .then(() => setCopied(true))
      .catch((err: unknown) => setError(`Could not copy: ${errorMessage(err)}`));
  };

  return (
    <section>
      <h3 className="font-medium text-sm">Claude Code</h3>
      <label className="mt-2 flex items-start gap-2.5">
        <input
          type="checkbox"
          checked={info?.enabled ?? false}
          disabled={info === null}
          onChange={(e) => apply(() => commands.mcpSetEnabled(e.target.checked))}
          className="mt-0.5 size-4 accent-gold"
        />
        <span className="text-mist text-sm">Let Claude Code work with PixAlbum</span>
      </label>
      <p className="mt-1.5 pl-6.5 text-dim text-xs">
        {info?.enabled
          ? "Claude Code can read the open project and rate, flag and label its photos. Only programs on this computer that have the token can connect."
          : "Off: PixAlbum does not listen for Claude Code."}
      </p>
      {info?.running && (
        <div className="mt-3 pl-6.5">
          <p className="text-mist text-xs">Run this once in a terminal to add PixAlbum:</p>
          <code className="mt-1.5 block break-all rounded-md border border-line bg-canvas/60 px-2.5 py-2 font-mono text-[11px] text-mist leading-relaxed">
            {maskToken(info.command)}
          </code>
          <div className="mt-2 flex items-center gap-2">
            <button
              type="button"
              onClick={copy}
              className="rounded-lg border border-line px-3 py-1.5 text-mist text-sm hover:bg-line/50 hover:text-ink"
            >
              {copied ? "Copied" : "Copy command"}
            </button>
            <button
              type="button"
              onClick={() => apply(() => commands.mcpNewToken())}
              className="rounded-lg px-3 py-1.5 text-dim text-sm hover:bg-line/50 hover:text-ink"
            >
              New token
            </button>
          </div>
          <p className="mt-1.5 text-dim text-xs">
            A new token stops the old command from working; Claude Code then needs the new one.
          </p>
        </div>
      )}
      {info?.notice && (
        <p role="status" className="mt-1.5 pl-6.5 text-ember text-xs">
          {info.notice}
        </p>
      )}
      {error && (
        <p role="alert" className="mt-1.5 pl-6.5 text-ember text-xs">
          {error}
        </p>
      )}
    </section>
  );
}
