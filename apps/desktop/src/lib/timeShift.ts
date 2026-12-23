/** Camera clock shifts as people type them: "+0:03:12", "-8:00", "+2d 1:00:00". */

const DAY = 86_400;

/** "+0:03:12", "-8:00:00", "+2d 1:00:05" for a shift in seconds. */
export function formatShift(seconds: number): string {
  const sign = seconds < 0 ? "-" : "+";
  const total = Math.abs(Math.round(seconds));
  const days = Math.floor(total / DAY);
  const rest = total % DAY;
  const h = Math.floor(rest / 3600);
  const m = Math.floor((rest % 3600) / 60);
  const s = rest % 60;
  const clock = `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  return days > 0 ? `${sign}${days}d ${clock}` : `${sign}${clock}`;
}

/**
 * Seconds from "h:mm:ss" or "h:mm" (hours and minutes), with an optional sign and an optional
 * "Nd" for days; null when the text is not a shift. "0" and "" are no shift.
 */
export function parseShift(text: string): number | null {
  const t = text.trim().replace(/\s+/g, " ");
  if (t === "" || t === "0") return 0;
  const m = /^([+-]?)\s*(?:(\d+)\s*d\s*)?(?:(\d+):(\d{1,2})(?::(\d{1,2}))?)?$/i.exec(t);
  if (!m || (m[2] === undefined && m[3] === undefined)) return null;
  const [, sign, days, hours, minutes, secs] = m;
  if (Number(minutes ?? 0) > 59 || Number(secs ?? 0) > 59) return null;
  const total =
    Number(days ?? 0) * DAY +
    Number(hours ?? 0) * 3600 +
    Number(minutes ?? 0) * 60 +
    Number(secs ?? 0);
  return sign === "-" ? -total : total;
}

/** The largest shift the app takes (ten years), in seconds. */
export const MAX_SHIFT = 10 * 366 * DAY;
