import { commands } from "@pixalbum/bindings";
import { useEffect } from "react";
import { inApp } from "../../lib/app";

let lastSent = "";

/**
 * Tells the app which photos are on screen, so their thumbnails are made first. `ids` should
 * hold only photos still waiting for previews. Sent 150 ms after scrolling settles.
 */
export function usePrioritize(ids: readonly number[]): void {
  const key = ids.join(",");
  useEffect(() => {
    if (!inApp || key === lastSent) return;
    const timer = setTimeout(() => {
      lastSent = key;
      const list = key ? key.split(",").map(Number) : [];
      commands.thumbsPrioritize(list).catch(() => {
        // Only an ordering hint: previews still get made without it.
        lastSent = "";
      });
    }, 150);
    return () => clearTimeout(timer);
  }, [key]);
}
