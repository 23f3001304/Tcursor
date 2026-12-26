import { Btn, Disclosure, Item, Presets } from "../../../editor/controls/Controls";
import { DEFAULT_ZOOM } from "../../../editor/shell/settings/projectDefaults";
import { ZoomFields, ZoomTuning } from "../../../editor/shell/settings/ZoomFields";
import type { ZoomSettings } from "../settings";
import type { TabProps } from "../SettingsPage";

type Feel = "subtle" | "balanced" | "punchy";
type FeelParts = Pick<ZoomSettings, "target_scale" | "smoothness" | "hold_ms">;

const FEELS: Record<Feel, FeelParts> = {
  subtle: { target_scale: 1.6, smoothness: 0.16, hold_ms: 1800 },
  balanced: { target_scale: 2.2, smoothness: 0.1, hold_ms: 2200 },
  punchy: { target_scale: 2.8, smoothness: 0.07, hold_ms: 1400 },
};

const OPTIONS: { value: Feel; label: string }[] = [
  { value: "subtle", label: "Subtle" },
  { value: "balanced", label: "Balanced" },
  { value: "punchy", label: "Punchy" },
];

export function feelOf(z: ZoomSettings): Feel | null {
  const keys = Object.keys(FEELS.subtle) as (keyof FeelParts)[];
  const fits = (f: FeelParts) => keys.every((k) => Math.abs(f[k] - z[k]) < 0.001);
  return OPTIONS.find((o) => fits(FEELS[o.value]))?.value ?? null;
}

export function ZoomTab({ settings: { zoom }, set }: TabProps) {
  const setZoom = (patch: Partial<ZoomSettings>) => set({ zoom: { ...zoom, ...patch } });
  return (
    <>
      <Item>
        <h3>How zooms feel</h3>
        <Presets
          value={feelOf(zoom)}
          options={OPTIONS}
          onPick={(f) => setZoom(FEELS[f])}
          ariaLabel="How zooms feel"
        />
        <ZoomFields zoom={zoom} set={setZoom} />
      </Item>
      <Item>
        <Disclosure id="hud-zoom">
          <ZoomTuning zoom={zoom} set={setZoom} />
          <Btn
            kind="soft"
            onClick={() =>
              setZoom({
                ...DEFAULT_ZOOM,
                camera_shrink: zoom.camera_shrink,
                camera_shrink_min: zoom.camera_shrink_min,
              })
            }
          >
            Reset zooms
          </Btn>
        </Disclosure>
      </Item>
    </>
  );
}
