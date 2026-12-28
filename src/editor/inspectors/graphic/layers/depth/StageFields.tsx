import type { Eye } from "../../../../../shared/art/depth";
import type { Part, PartChange } from "../../../../../shared/art/types";
import { SwitchRow } from "../../../../controls/Controls";
import { pct } from "../../../parts/item";
import { ByHand } from "../ByHand";

const degrees = (v: number) => `${Math.round(v)}°`;

export function StageFields({ part, put }: { part: Part; put: (change: PartChange) => unknown }) {
  const { eye = {}, floor } = part;
  const from = (change: Eye) => put({ eye: change });
  return (
    <>
      <ByHand
        label="Seen from the side"
        value={eye.turn}
        usual={0}
        n={1}
        min={-90}
        max={90}
        show={degrees}
        onChange={(turn) => from({ turn })}
      />
      <ByHand
        label="Seen from above"
        value={eye.tip}
        usual={0}
        n={1}
        min={-20}
        max={80}
        show={degrees}
        onChange={(tip) => from({ tip })}
      />
      <ByHand
        label="Closer"
        value={eye.zoom}
        usual={1}
        n={1}
        min={0.4}
        max={3}
        step={0.01}
        show={(v) => pct(v * 100)}
        onChange={(zoom) => from({ zoom })}
      />
      <SwitchRow
        label="Floor"
        hint="Carries the shadows"
        on={!!floor}
        onChange={(on) => void put({ floor: on ? {} : null })}
      />
    </>
  );
}
