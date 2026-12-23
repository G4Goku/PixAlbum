/** Cached images the app serves for each photo: grid thumbnail, loupe preview, embedded thumbnail. */
export type CachedImage = "t" | "p" | "e";

/**
 * URL of a photo's cached image, served by the app's `pxa` protocol. Windows webviews reach
 * custom protocols as `http://<scheme>.localhost`; macOS and Linux use `<scheme>://localhost`.
 * Until the image is made, a smaller one stands in (uncached), so ask again once
 * `PreviewsReadyEvent` names the photo.
 */
export function pxaUrl(image: CachedImage, photoId: number, userAgent = navigator.userAgent) {
  const base = /Windows/i.test(userAgent) ? "http://pxa.localhost" : "pxa://localhost";
  return `${base}/${image}/${photoId}`;
}
