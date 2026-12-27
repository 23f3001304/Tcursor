import { IconPlus, IconX } from "@tabler/icons-react";
import { MAX_STILLS } from "../../../../shared/looks/look";
import { clock } from "../../../util/clock";

export function thumbAt(thumbs: readonly string[], ms: number, dur: number): string | undefined {
  const at = Math.floor((ms / Math.max(1, dur)) * thumbs.length);
  return thumbs[Math.max(0, Math.min(thumbs.length - 1, at))];
}

export function Moments({
  stills,
  thumbs,
  dur,
  now,
  onSeek,
  onChange,
}: {
  stills: readonly number[];
  thumbs: readonly string[];
  dur: number;
  now: () => number;
  onSeek: (ms: number) => void;
  onChange: (stills: number[]) => void;
}) {
  return (
    <>
      <h3>Screens to show</h3>
      <p>
        {stills.length
          ? "Move the playhead to another moment to add it."
          : "The moments are chosen for you. Move the playhead and add your own."}
      </p>
      <div className="e-moments" role="group" aria-label="Screens to show">
        {stills.map((ms, i) => {
          const pic = thumbAt(thumbs, ms, dur);
          return (
            <span key={`${ms}-${i}`}>
              <button
                type="button"
                className="pic"
                aria-label={`Go to ${clock(ms, 0)}`}
                title={`Go to ${clock(ms, 0)}`}
                style={pic ? { backgroundImage: `url("${pic}")` } : undefined}
                onClick={() => onSeek(ms)}
              />
              <button
                type="button"
                className="off"
                aria-label={`Remove ${clock(ms, 0)}`}
                title="Remove"
                onClick={() => onChange(stills.filter((_, k) => k !== i))}
              >
                <IconX size={12} stroke={2.2} />
              </button>
              <small>{clock(ms, 0)}</small>
            </span>
          );
        })}
        {stills.length < MAX_STILLS && (
          <button
            type="button"
            className="add"
            aria-label="Add this moment"
            title="Add the moment under the playhead"
            onClick={() => onChange([...stills, Math.round(now())])}
          >
            <IconPlus size={16} />
          </button>
        )}
      </div>
    </>
  );
}
