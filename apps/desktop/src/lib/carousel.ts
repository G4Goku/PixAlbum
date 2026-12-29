/** The most slides Instagram takes in one post (`PER_POST` in album-proof's carousel.rs). */
export const PER_POST = 20;

/** One slide for the cover, two for each spread. */
export function slideCount(spreads: number, cover: boolean): number {
  return spreads * 2 + (cover ? 1 : 0);
}

/** Posts needed when a spread's two slides never part: the cover takes the room of a spread. */
export function postCount(spreads: number, cover: boolean): number {
  return Math.ceil((spreads + (cover ? 1 : 0)) / (PER_POST / 2));
}

/** "19 slides in one post", or how a longer carousel is cut. */
export function countLine(spreads: number, cover: boolean): string {
  const slides = slideCount(spreads, cover);
  const posts = postCount(spreads, cover);
  if (posts <= 1) return `${slides} slides in one post`;
  return `${slides} slides in ${posts} posts: Instagram takes ${PER_POST} a post`;
}

/** The chosen spreads still in the album, in album order; every spread when none are chosen. */
export function carouselSpreads(chosen: readonly number[], spreadIds: readonly number[]): number[] {
  const there = spreadIds.filter((id) => chosen.includes(id));
  return there.length > 0 ? there : [...spreadIds];
}
