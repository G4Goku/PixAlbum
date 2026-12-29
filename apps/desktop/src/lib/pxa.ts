/** Cached images the app serves for each photo: grid thumbnail, loupe preview, embedded thumbnail. */
export type CachedImage = "t" | "p" | "e";

/**
 * URL of a photo's cached image, served by the app's `pxa` protocol. Windows webviews reach
 * custom protocols as `http://<scheme>.localhost`; macOS and Linux use `<scheme>://localhost`.
 * Until the image is made, a smaller one stands in (uncached), so ask again once
 * `PreviewsReadyEvent` names the photo.
 */
export function pxaUrl(image: CachedImage, photoId: number, userAgent = navigator.userAgent) {
  return `${pxaBase(userAgent)}/${image}/${photoId}`;
}

/** URL of the text of one of the open project's own looks (`looks/<id>.cube`). */
export function lookUrl(id: string, userAgent = navigator.userAgent) {
  return `${pxaBase(userAgent)}/look/${encodeURIComponent(id)}`;
}

/** URL of the file of one of the user's own fonts. */
export function fontUrl(id: string, userAgent = navigator.userAgent) {
  return `${pxaBase(userAgent)}/font/${encodeURIComponent(id)}`;
}

/** URL of the editor's latest soft-proof (`commands.spreadProof`'s token). */
export function proofUrl(token: number, userAgent = navigator.userAgent) {
  return `${pxaBase(userAgent)}/proof/${token}`;
}

/** URL of one side of a spread's then-and-now (`commands.proofCompare`'s tokens). */
export function compareUrl(token: number, userAgent = navigator.userAgent) {
  return `${pxaBase(userAgent)}/compare/${token}`;
}

function pxaBase(userAgent: string): string {
  return /Windows/i.test(userAgent) ? "http://pxa.localhost" : "pxa://localhost";
}
