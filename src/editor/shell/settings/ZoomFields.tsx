import type { ZoomSettings } from "../../../hud/settings/settings";
import { Segmented, Slider, SwitchRow } from "../../controls/Controls";

const CLICKS = [
  { value: "1", label: "One click" },
  { value: "2", label: "Two clicks" },
  { value: "3", label: "Three clicks" },
] as const;

export const clicksChoice = (clicks: number) => CLICKS[clicks <= 1 ? 0 : clicks === 2 ? 1 : 2].value;

const SPEED = { min: 0.04, max: 0.3 };

export const speedPct = (smoothness: number) =>
  Math.round(((smoothness - SPEED.min) / (SPEED.max - SPEED.min)) * 100);
export const speedOf = (pct: number) => +(SPEED.min + (pct / 100) * (SPEED.max - SPEED.min)).toFixed(3);

const percent = (v: number) => `${Math.round(v)}%`;

interface Fields {
  zoom: ZoomSettings;
  set: (patch: Partial<ZoomSettings>) => void;
}

export function ZoomFields({ zoom, set }: Fields) {
  return (
    <>
      <SwitchRow
        label="Zoom at my clicks when a recording opens"
        on={zoom.auto_apply ?? false}
        onChange={(auto_apply) => set({ auto_apply })}
      />
      <Slider
        min={1.2}
        max={4}
        step={0.1}
        value={zoom.target_scale}
        onChange={(target_scale) => set({ target_scale })}
        label="Zoom amount"
        formatValue={(v) => `${v.toFixed(1)}×`}
      />
    </>
  );
}

export function ZoomTuning({ zoom, set }: Fields) {
  return (
    <>
      <h3>Zooms at clicks</h3>
      <Segmented
        value={clicksChoice(zoom.clicks)}
        options={[...CLICKS]}
        onChange={(v) => set({ clicks: Number(v) })}
        ariaLabel="Clicks that start a zoom"
      />
      <Slider
        min={0.6}
        max={5}
        step={0.1}
        value={+(zoom.hold_ms / 1000).toFixed(1)}
        onChange={(v) => set({ hold_ms: Math.round(v * 1000) })}
        label="Stay after the last click"
        formatValue={(v) => `${v.toFixed(1)} s`}
      />
      <SwitchRow
        label="Stay while I type"
        on={zoom.smart_hold}
        onChange={(smart_hold) => set({ smart_hold })}
      />
      <h3>Following the cursor</h3>
      <Slider
        min={0}
        max={100}
        step={1}
        value={speedPct(zoom.smoothness)}
        onChange={(v) => set({ smoothness: speedOf(v) })}
        label="Speed"
        formatValue={percent}
      />
      <Slider
        min={0}
        max={400}
        step={10}
        value={zoom.camera_smoothing_ms}
        onChange={(v) => set({ camera_smoothing_ms: Math.round(v) })}
        label="Smoothing"
        formatValue={(v) => (v === 0 ? "Off" : `${v} ms`)}
      />
      <p>Smoothing is calmer, but the picture trails the cursor a little.</p>
    </>
  );
}
