import type { EffectRegion } from "../../../shared/edit";
import { Slider } from "../../controls/Controls";
import type { Span } from "../../timeline/model/blocks";
import { pct, type PatchOf } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { Times } from "../parts/Times";
import { withSide, type maskLook } from "./maskModel";

const SIDES = ["Left", "Top", "Width", "Height"] as const;

export function MaskTuning({
  effect,
  look,
  room,
  upd,
}: {
  effect: EffectRegion;
  look: ReturnType<typeof maskLook>;
  room: Span | null;
  upd: (patch: PatchOf<"update_effect">) => void;
}) {
  const { rect } = look;
  return (
    <>
      <Slider
        min={0}
        max={50}
        step={1}
        value={look.corners}
        onChange={(v) => upd({ roundness: v / 100 })}
        label="Corners"
        formatValue={pct}
      />
      <Slider
        min={0}
        max={5}
        step={0.1}
        value={look.soft}
        onChange={(v) => upd({ feather: v / 100 })}
        label="Soft edge"
        formatValue={(v) => `${v.toFixed(1)}%`}
      />
      <Seconds label="Fade in" ms={effect.fade_in_ms} onChange={(fade_in_ms) => upd({ fade_in_ms })} />
      <Seconds label="Fade out" ms={effect.fade_out_ms} onChange={(fade_out_ms) => upd({ fade_out_ms })} />
      {room &&
        SIDES.map((label, i) => (
          <Slider
            key={label}
            min={i < 2 ? 0 : 1}
            max={Math.max(1, Math.round((1 - rect[(i + 2) % 4]) * 100))}
            step={1}
            value={Math.round(rect[i] * 100)}
            onChange={(v) => upd({ rect: withSide(rect, i as 0 | 1 | 2 | 3, v) })}
            label={label}
            formatValue={pct}
          />
        ))}
      <Times
        s={effect.start_ms}
        e={effect.end_ms}
        room={room}
        onStart={(start_ms) => upd({ start_ms })}
        onEnd={(end_ms) => upd({ end_ms })}
      />
    </>
  );
}
