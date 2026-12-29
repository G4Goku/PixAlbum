import type { ProofRoundView } from "@pixalbum/bindings";

/** "Proof 2, made 29 Dec 2026, 31 pages". */
export function roundLine(round: ProofRoundView, locale?: string): string {
  const made = new Date(round.atMs ?? 0).toLocaleDateString(locale, {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
  const s = round.pages === 1 ? "" : "s";
  return `Proof ${round.n}, made ${made}, ${round.pages} page${s}`;
}

/** The number the next proof takes. */
export function nextRound(rounds: ProofRoundView[] | null): number {
  return (rounds ?? []).reduce((most, r) => Math.max(most, r.n), 0) + 1;
}
