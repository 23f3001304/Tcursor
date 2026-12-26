import type { Speed } from "../../../shared/edit";
import { FACTOR_MAX, FACTOR_MIN } from "../../../shared/math/remap";
import { Cards, Disclosure, Item, Slider } from "../../controls/Controls";
import { seconds } from "../../util/clock";
import { choice, type ItemProps, type PatchOf } from "../parts/item";
import { Times } from "../parts/Times";
import { snapFactor, SPEEDS, timesText, totalMs } from "./timeModel";

export function SpeedInspector({ spans, ids, room, onApply }: ItemProps & { spans: readonly Speed[] }) {
  const speed = spans[0];
  const upd = (patch: PatchOf<"update_speed">) =>
    void onApply({ op: "update_speed", id: speed.id, ...patch });
  const plays = spans.reduce((sum, s) => sum + (s.end_ms - s.start_ms) / s.factor, 0);
  return (
    <>
      <Item>
        <Cards
          label="Speed"
          bare
          cols={4}
          options={SPEEDS.map((v) => ({
            value: v,
            label: timesText(Number(v)),
            art: <strong>{timesText(Number(v))}</strong>,
          }))}
          value={SPEEDS.find((v) => Number(v) === speed.factor) ?? null}
          onChange={choice<string>(ids, String(speed.factor), (v) => upd({ factor: Number(v) }))}
        />
        <p>
          {seconds(totalMs(spans))} now plays in {seconds(plays)}.
        </p>
      </Item>
      <Item>
        <Disclosure id="speed">
          <Slider
            min={FACTOR_MIN}
            max={FACTOR_MAX}
            step={0.05}
            value={speed.factor}
            onChange={(v) => upd({ factor: snapFactor(v) })}
            label="Exact speed"
            formatValue={timesText}
          />
          <Times
            s={speed.start_ms}
            e={speed.end_ms}
            room={room}
            onStart={(start_ms) => upd({ start_ms })}
            onEnd={(end_ms) => upd({ end_ms })}
          />
        </Disclosure>
      </Item>
    </>
  );
}
