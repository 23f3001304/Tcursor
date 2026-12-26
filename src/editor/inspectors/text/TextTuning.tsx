import type { TextAnim, TextItem, TextSize } from "../../../shared/edit";
import { Picker, Segmented, Slider } from "../../controls/Controls";
import { MotionField } from "../../motion/MotionField";
import { TEXT_KIND_OPTIONS } from "../../panels/textStyles";
import type { Span } from "../../timeline/model/blocks";
import { choice, pct, type PatchOf } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { Times } from "../parts/Times";
import { SpotGrid } from "./fields/SpotGrid";
import { SIZE_OPTIONS, textGraphInput } from "./textModel";

const SIZES = SIZE_OPTIONS.map((o) => ({ value: o.value as TextSize, label: o.label }));

export function TextTuning({
  item,
  ids,
  ways,
  room,
  upd,
}: {
  item: TextItem;
  ids: readonly string[];
  ways: { value: TextAnim; label: string; title: string }[];
  room: Span | null;
  upd: (patch: PatchOf<"update_text">) => void;
}) {
  const [x, y] = item.offset;
  const nudge = (label: string, value: number, to: (v: number) => [number, number]) => (
    <Slider
      min={-50}
      max={50}
      step={1}
      value={Math.round(value * 100)}
      onChange={(v) => upd({ offset: to(v / 100) })}
      label={label}
      formatValue={pct}
    />
  );
  return (
    <>
      <Segmented
        value={item.size}
        options={SIZES}
        onChange={choice(ids, item.size, (size) => upd({ size }))}
        ariaLabel="Size"
      />
      <SpotGrid value={item.pos} onChange={choice(ids, item.pos, (pos) => upd({ pos }))} />
      {nudge("Move across", x, (v) => [v, y])}
      {nudge("Move down", y, (v) => [x, v])}
      <Picker
        value={item.kind}
        options={TEXT_KIND_OPTIONS}
        onChange={choice(ids, item.kind, (kind) => upd({ kind }))}
        ariaLabel="Kind of text"
        label={`Kind: ${TEXT_KIND_OPTIONS.find((k) => k.value === item.kind)?.label}`}
      />
      <h3>Coming and going</h3>
      <MotionField
        input={textGraphInput(item)}
        easing={item.easing}
        onPatch={(p) => upd({ easing: p.easing ?? p.easing_out, in_ms: p.inMs, out_ms: p.outMs })}
      />
      <Seconds label="Arrives in" ms={item.in_ms} onChange={(in_ms) => upd({ in_ms })} />
      <Seconds label="Leaves in" ms={item.out_ms} onChange={(out_ms) => upd({ out_ms })} />
      <Picker
        value={item.anim_out}
        options={ways.map((w) => ({ ...w, label: `Leaves with ${w.label.toLowerCase()}` }))}
        onChange={choice(ids, item.anim_out, (anim_out) => upd({ anim_out }))}
        ariaLabel="Leaves with"
      />
      <Times
        s={item.start_ms}
        e={item.end_ms}
        room={room}
        onStart={(start_ms) => upd({ start_ms })}
        onEnd={(end_ms) => upd({ end_ms })}
      />
    </>
  );
}
