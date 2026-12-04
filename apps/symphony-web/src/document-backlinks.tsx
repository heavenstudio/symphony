// A native disclosure in the ordinary reader. Opening it once mounts the deferred list;
// closing it preserves the result. A different document or checkout gets a fresh disclosure.
import { useState } from "react";
import { chunkFailed, useChunk } from "./chunk";

export interface BacklinksProps {
  path: string;
  scope: string;
}

const load = () => import("./document-backlinks-list");

function Opened(props: BacklinksProps) {
  const [chunk, missing, retry] = useChunk(load);
  if (missing) return chunkFailed("Document links", retry);
  if (chunk) return <chunk.BacklinksList {...props} />;
  return (
    <p role="status" aria-busy="true">
      Loading links…
    </p>
  );
}

function Disclosure(props: BacklinksProps) {
  const [visited, setVisited] = useState(false);
  return (
    <details
      className="document-backlinks"
      onToggle={(event) => {
        if (event.currentTarget.open) setVisited(true);
      }}
    >
      <summary>Links to this document</summary>
      {visited && <Opened {...props} />}
    </details>
  );
}

export function DocumentBacklinks({ path, scope }: BacklinksProps) {
  return <Disclosure key={JSON.stringify([scope, path])} path={path} scope={scope} />;
}
