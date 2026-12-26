import type { EffectRegion } from "../../../shared/edit";
import { Disclosure, Item, Segmented, Slider } from "../../controls/Controls";
import { DIM_RANGE, hides, strengthOf } from "../../model/strength";
import { pct, type ItemProps, type PatchOf } from "../parts/item";
import { maskLook, type CoverKind } from "./maskModel";
import { MaskTuning } from "./MaskTuning";

const HIDE_WITH: { value: CoverKind; label: string }[] = [
  { value: "blur", label: "Blur" },
  { value: "pixelate", label: "Squares" },
];

export function MaskInspector({
  effect,
  usualDim,
  room,
  onApply,
  onCover,
}: ItemProps & {
  effect: EffectRegion;
  usualDim: number;
  onCover: (kind: CoverKind) => void;
}) {
  const upd = (patch: PatchOf<"update_effect">) =>
    void onApply({ op: "update_effect", id: effect.id, ...patch });
  const look = maskLook(effect);
  return (
    <>
      <Item>
        {!hides(effect.kind) ? (
          <Slider
            min={DIM_RANGE[0] * 100}
            max={DIM_RANGE[1] * 100}
            step={1}
            value={Math.round((effect.dim ?? usualDim) * 100)}
            onChange={(v) => upd({ dim: v / 100 })}
            label="Darkness"
            formatValue={pct}
          />
        ) : (
          <>
            <Segmented
              value={effect.kind}
              options={HIDE_WITH}
              onChange={(kind) => {
                if (kind !== effect.kind) onCover(kind);
              }}
              ariaLabel="Hide with"
            />
            <Slider
              min={0}
              max={100}
              step={1}
              value={look.strength}
              onChange={(v) => upd({ strength: strengthOf(v) })}
              label="Strength"
              formatValue={pct}
            />
          </>
        )}
      </Item>
      <Item>
        <p>Drag it on the picture to move it, or pull a corner.</p>
      </Item>
      <Item>
        <Disclosure id="mask">
          <MaskTuning effect={effect} look={look} room={room} upd={upd} />
        </Disclosure>
      </Item>
    </>
  );
}
