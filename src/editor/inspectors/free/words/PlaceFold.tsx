import { Disclosure, Slider } from "../../../controls/Controls";
import { inUse } from "../model/notes";
import { HOLDS } from "../model/options";
import { Choice } from "../parts/Choice";
import type { FreeProps } from "../parts/props";

const degrees = (v: number) => `${Math.round(v)}°`;

export function PlaceFold({ w, send }: FreeProps) {
  const { spot } = w;
  const [back, side] = spot.lean;
  const note = inUse([
    spot.turn !== 0 && "Turned",
    (back !== 0 || side !== 0) && "Leaning",
    spot.hold === "window" && "On the window",
  ]);
  return (
    <Disclosure id="free-place" label="Turn and place" note={note}>
      <Slider
        min={-180}
        max={180}
        step={1}
        value={spot.turn}
        onChange={(turn) => void send({ spot: { turn } })}
        label="Turn"
        formatValue={degrees}
      />
      <Slider
        min={-80}
        max={80}
        step={1}
        value={side}
        onChange={(v) => void send({ spot: { lean: [back, v] } })}
        label="Lean to the side"
        formatValue={degrees}
      />
      <Slider
        min={-80}
        max={80}
        step={1}
        value={back}
        onChange={(v) => void send({ spot: { lean: [v, side] } })}
        label="Lean back"
        formatValue={degrees}
      />
      <Choice
        label="Lies on"
        value={spot.hold}
        options={HOLDS}
        onChange={(hold) => send({ spot: { hold } })}
      />
      <Slider
        min={0}
        max={100}
        step={1}
        value={Math.round(spot.at[0] * 100)}
        onChange={(v) => void send({ spot: { at: [v / 100, spot.at[1]] } })}
        label="Across"
        formatValue={(v) => `${Math.round(v)}%`}
      />
      <Slider
        min={0}
        max={100}
        step={1}
        value={Math.round(spot.at[1] * 100)}
        onChange={(v) => void send({ spot: { at: [spot.at[0], v / 100] } })}
        label="Down"
        formatValue={(v) => `${Math.round(v)}%`}
      />
    </Disclosure>
  );
}
