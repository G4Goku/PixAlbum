const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/**
 * "Just now", "5 minutes ago", "yesterday", then a short date once it is a week old.
 * Rust `f64` fields arrive as `number | null` (NaN serialises as null); null gives "".
 */
export function formatOpened(ms: number | null, now = Date.now(), locale?: string): string {
  if (ms === null) return "";
  const diff = ms - now;
  const age = Math.abs(diff);
  if (age < MINUTE) return "Just now";
  const rtf = new Intl.RelativeTimeFormat(locale, { numeric: "auto" });
  if (age < HOUR) return rtf.format(Math.round(diff / MINUTE), "minute");
  if (age < DAY) return rtf.format(Math.round(diff / HOUR), "hour");
  if (age < 7 * DAY) return rtf.format(Math.round(diff / DAY), "day");
  return new Date(ms).toLocaleDateString(locale, {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
}
