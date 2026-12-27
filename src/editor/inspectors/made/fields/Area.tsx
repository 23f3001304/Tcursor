import type { LookChange, Rect4 } from "../../../../shared/looks/types";
import { Choice } from "../../free/parts/Choice";

const WHERE = [
  { value: "window", label: "Whole window" },
  { value: "box", label: "My box", title: "Stays where you put it" },
];

export function Area({
  rect,
  mid,
  upd,
}: {
  rect: Rect4 | undefined;
  mid: () => Rect4;
  upd: (change: LookChange) => void;
}) {
  return (
    <>
      <Choice
        label="Place"
        value={rect ? "box" : "window"}
        options={WHERE}
        onChange={(v) => {
          if ((v === "box") !== !!rect) upd({ rect: v === "box" ? mid() : null });
        }}
      />
      {rect && <p>Drag the box on the picture.</p>}
    </>
  );
}
