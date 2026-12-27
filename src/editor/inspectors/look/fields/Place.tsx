import { IconPlus, IconX } from "@tabler/icons-react";
import type { LookEntry } from "../../../../shared/looks/catalog";
import { MAX_PARTS } from "../../../../shared/looks/look";
import type { Look, LookChange, Rect4 } from "../../../../shared/looks/types";
import { Btn, Segmented } from "../../../controls/Controls";
import { boxAround } from "../../../timeline/model/lookThings";

const WHERE = [
  { value: "box", label: "My box", title: "Stays where you put it" },
  { value: "pointer", label: "The pointer", title: "Follows your mouse in the recording" },
];
const STEP = 0.08;

// A new box next to the last one, so it never hides under it.
export function nextPart(parts: readonly Rect4[]): Rect4 {
  const last = parts[parts.length - 1];
  if (!last) return boxAround([0.5, 0.5]);
  const [x, y, w, h] = last;
  const on = (at: number, size: number) => (at + STEP + size <= 1 ? at + STEP : 0);
  return [on(x, w), on(y, h), w, h];
}

export function Place({
  look,
  entry,
  mid,
  upd,
}: {
  look: Look;
  entry: LookEntry;
  mid: () => Rect4;
  upd: (change: LookChange) => void;
}) {
  if (entry.needs.includes("rect"))
    return (
      <>
        <div className="e-choice">
          <span>Place</span>
          <Segmented
            value={look.rect ? "box" : "pointer"}
            options={WHERE}
            onChange={(v) => {
              if ((v === "box") !== !!look.rect) upd({ rect: v === "box" ? mid() : null });
            }}
            ariaLabel="Place"
          />
        </div>
        {look.rect && <p>Drag the box on the picture.</p>}
      </>
    );
  if (!entry.needs.includes("parts")) return null;
  const parts = look.parts ?? [];
  return (
    <>
      <h3>Parts that come forward</h3>
      <p>
        {parts.length
          ? "Drag the boxes on the picture."
          : "The parts are found for you. Add boxes to choose them yourself."}
      </p>
      {parts.length > 0 && (
        <div className="e-parts" role="group" aria-label="Boxes">
          {parts.map((_, i) => (
            <span key={i}>
              {i + 1}
              <button
                type="button"
                aria-label={`Remove box ${i + 1}`}
                title="Remove"
                onClick={() => upd({ parts: parts.filter((_q, k) => k !== i) })}
              >
                <IconX size={13} stroke={2} />
              </button>
            </span>
          ))}
        </div>
      )}
      {parts.length < MAX_PARTS && (
        <Btn
          kind="soft"
          icon={<IconPlus size={15} />}
          onClick={() => upd({ parts: [...parts, nextPart(parts)] })}
        >
          Add a box
        </Btn>
      )}
    </>
  );
}
