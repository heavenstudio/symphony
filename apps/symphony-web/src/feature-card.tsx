// The native feature detail itself loads on the first press. The caller owns the stable trigger.
import { useRef, useState } from "react";
import { chunkFailed, useChunk } from "./chunk";
import type { DetailProps } from "./feature-detail";
import { featureFragment, interactiveAddress } from "./interactive-address";

const loadDetail = () => import("./feature-detail").then((chunk) => chunk.OpenFeature);

function DetailChunk(props: DetailProps) {
  const [Detail, failed, retry] = useChunk(loadDetail);
  if (Detail) return <Detail {...props} />;
  return failed ? (
    chunkFailed("The feature details", retry, true)
  ) : (
    <span role="status">Opening feature…</span>
  );
}
export function FeatureCard({
  src,
  title,
  status,
}: {
  src: string;
  title: string;
  status: string;
}) {
  const [opened, setOpened] = useState(false);
  const opener = useRef<HTMLButtonElement>(null);
  if (!title.trim() || !status.trim() || !interactiveAddress(src) || !featureFragment(src))
    return <span>Feature unavailable: {title || src}</span>;
  return (
    <>
      <button
        type="button"
        className="feature-card"
        aria-haspopup="dialog"
        ref={opener}
        onClick={() => setOpened(true)}
      >
        <span className="feature-card-title">{title}</span>
        <span className="feature-card-status">{status}</span>
      </button>
      {opened && (
        <DetailChunk
          src={src}
          title={title}
          close={() => {
            setOpened(false);
            opener.current?.focus({ preventScroll: true });
          }}
        />
      )}
    </>
  );
}
