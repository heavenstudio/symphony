// Addresses for the reader's optional graph mode, under the current project and checkout.
// They keep ordinary shell history and do not load graph code or data on a reading visit.

import { href, scoped } from "./project";

export function graphPath(path: string, scope: string): string {
  const prefix = `@${scope}/`;
  return (scope !== "" && path.startsWith(prefix) ? path.slice(prefix.length) : path).replace(
    /^\/+|\/+$/g,
    "",
  );
}

export function readerAddress(path: string, scope: string, folder: boolean): string {
  const canonical = graphPath(path, scope);
  return href(
    scoped(
      scope,
      `/${canonical.split("/").map(encodeURIComponent).join("/")}${folder && canonical !== "" ? "/" : ""}`,
    ),
  );
}
