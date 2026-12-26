import type { ClickFxSettings } from "../../../hud/settings/settings";
import type { EffectRegion } from "../../../shared/edit";
import { Btn, Colors, Slider, SwitchRow } from "../../controls/Controls";
import type { Span } from "../../timeline/model/blocks";
import { pct, type PatchOf } from "../parts/item";
import { Seconds } from "../parts/Seconds";
import { Times } from "../parts/Times";
import {
  asUsual,
  GLOWS,
  hasGlow,
  sameLook,
  USE_USUAL,
  usualLook,
  type SpotlightLook,
} from "./spotlightModel";

export function SpotlightTuning({
  effect,
  look,
  fx,
  room,
  upd,
  onFx,
  hasWebcam,
}: {
  effect: EffectRegion;
  look: SpotlightLook;
  fx: ClickFxSettings;
  room: Span | null;
  upd: (patch: PatchOf<"update_effect">) => void;
  onFx: (patch: Partial<ClickFxSettings>) => void;
  hasWebcam: boolean;
}) {
  return (
    <>
      <Slider
        min={2}
        max={25}
        step={1}
        value={Math.round(look.feather * 100)}
        onChange={(v) => upd({ feather: v / 100 })}
        label="Soft edge"
        formatValue={pct}
      />
      <Seconds label="Fade in" ms={effect.fade_in_ms} onChange={(fade_in_ms) => upd({ fade_in_ms })} />
      <Seconds label="Fade out" ms={effect.fade_out_ms} onChange={(fade_out_ms) => upd({ fade_out_ms })} />
      {!sameLook(look, usualLook(fx)) && (
        <>
          <Btn kind="soft" onClick={() => upd(USE_USUAL)}>
            Use the usual settings
          </Btn>
          <Btn
            kind="soft"
            title="Every spotlight you have not changed will look like this one"
            onClick={() => onFx(asUsual(look))}
          >
            Save as the usual settings
          </Btn>
        </>
      )}
      <Times
        s={effect.start_ms}
        e={effect.end_ms}
        room={room}
        onStart={(start_ms) => upd({ start_ms })}
        onEnd={(end_ms) => upd({ end_ms })}
      />
      {(hasGlow(look.mode) || hasWebcam) && <h3>Every spotlight</h3>}
      {hasGlow(look.mode) && (
        <Colors
          label="Glow"
          value={fx.spotlight_tint}
          options={GLOWS}
          onChange={(spotlight_tint) => onFx({ spotlight_tint })}
        />
      )}
      {hasWebcam && (
        <SwitchRow
          label="Dim the camera"
          on={fx.spotlight_dim_camera}
          onChange={(spotlight_dim_camera) => onFx({ spotlight_dim_camera })}
        />
      )}
    </>
  );
}
