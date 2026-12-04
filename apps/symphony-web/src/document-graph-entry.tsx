// The graph's lazy boundary. A reading visit imports neither its view nor its data transport.
// The shell keeps the same document kind and history while query view=graph selects this part.

import { chunkFailed, useChunk } from "./chunk";

const load = () => import("./document-graph");

export interface GraphPageProps {
  path: string;
  scope: string;
  folder: boolean;
}

export function DocumentGraphEntry(props: GraphPageProps) {
  const [chunk, missing, retry] = useChunk(load);
  if (missing) return chunkFailed("Document graph", retry);
  if (chunk === null)
    return (
      <p role="status" aria-busy="true">
        Loading graph…
      </p>
    );
  return <chunk.DocumentGraphPage {...props} />;
}
