// A view or feature link can open only an HTML asset inside the current project's entrypoints.
import { localAsset } from "./media-picture";
import { href, isDocumentRoute, isHtml, project } from "./project";

/** Resolve an HTML media address only inside a project entrypoint. */
export function interactiveAddress(src: string): string | null {
  let path = "";
  try {
    path = decodeURIComponent(src.split(/[?#]/)[0] ?? "");
  } catch {
    // A malformed wire address stays text, as does a path outside the project's entrypoints.
  }
  const route = path.replace(/^\/(?:@[^/]+\/)?/, "");
  if (
    !localAsset(src) ||
    !localAsset(path) ||
    path.split("/").some((part) => part === "." || part === "..") ||
    !isHtml(route) ||
    !isDocumentRoute(project(), route)
  ) {
    return null;
  }
  return href(src);
}

/** The stable fragment of a valid feature ID. */
export function featureFragment(src: string): string | null {
  const match = /#v=card&f=([^&#\s]+)$/.exec(src);
  if (!match) return null;
  try {
    decodeURIComponent(match[1] ?? "");
  } catch {
    return null;
  }
  return match[0];
}
