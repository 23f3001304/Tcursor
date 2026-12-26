import type { ClickFxSettings, SpotlightMode } from "../../../hud/settings/settings";
import type { EffectRegion } from "../../../shared/edit";
import { Disclosure, Item, rgbCss, Shelf, Slider } from "../../controls/Controls";
import { DIM_RANGE } from "../../model/strength";
import { choice, pct, type ItemProps, type PatchOf } from "../parts/item";
import { LOOKS, lookOf } from "./spotlightModel";
import { SpotlightTuning } from "./SpotlightTuning";

export function SpotlightInspector({
  effect,
  fx,
  ids,
  room,
  onApply,
  onFx,
  hasWebcam,
}: ItemProps & {
  effect: EffectRegion;
  fx: ClickFxSettings;
  onFx: (patch: Partial<ClickFxSettings>) => void;
  hasWebcam: boolean;
}) {
  const upd = (patch: PatchOf<"update_effect">) =>
    void onApply({ op: "update_effect", id: effect.id, ...patch });
  const look = lookOf(effect, fx);
  const glow = rgbCss(fx.spotlight_tint);
  return (
    <>
      <Item>
        <Slider
          min={DIM_RANGE[0] * 100}
          max={DIM_RANGE[1] * 100}
          step={1}
          value={Math.round(look.dim * 100)}
          onChange={(v) => upd({ dim: v / 100 })}
          label="Darkness"
          formatValue={pct}
        />
        <Slider
          min={5}
          max={30}
          step={1}
          value={Math.round(look.radius * 100)}
          onChange={(v) => upd({ radius: v / 100 })}
          label="Circle"
          formatValue={pct}
        />
      </Item>
      <Item>
        <Shelf
          label="Look"
          many="looks"
          count={3}
          options={LOOKS.map((l) => ({
            ...l,
            art: <i className={`e-card-pic e-beam beam-${l.value}`} style={{ color: glow }} />,
          }))}
          value={look.mode}
          onChange={choice<string>(ids, look.mode, (mode) => upd({ mode: mode as SpotlightMode }))}
        />
      </Item>
      <Item>
        <p>The light follows your cursor.</p>
      </Item>
      <Item>
        <Disclosure id="spotlight">
          <SpotlightTuning
            effect={effect}
            look={look}
            fx={fx}
            room={room}
            upd={upd}
            onFx={onFx}
            hasWebcam={hasWebcam}
          />
        </Disclosure>
      </Item>
    </>
  );
}
