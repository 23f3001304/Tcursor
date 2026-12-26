import type { ModeAppearance, ZoomSettings } from "../../../hud/settings/settings";
import {
  ASPECTS,
  DEFAULT_RING,
  MODE_SLIDERS,
  RING_WIDTH_SLIDER,
  SLIDERS,
  pct,
  type Knob,
  type ModeKey,
} from "../../../hud/preferences/appearanceFields";
import { Colors, Segmented, Slider, SwitchRow, type NamedColor } from "../../controls/Controls";

const RING_COLOURS: NamedColor[] = [
  { name: "White", rgb: [255, 255, 255] },
  { name: "Blue", rgb: [59, 130, 246] },
  { name: "Green", rgb: [34, 197, 94] },
  { name: "Orange", rgb: [245, 158, 11] },
];

const NAMES: Partial<Record<Knob, string>> = { cam_margin_x: "Side gap", cam_margin_y: "Edge gap" };

type SetLook = (patch: Partial<ModeAppearance>) => void;

export function CameraRing({ ma, set }: { ma: ModeAppearance; set: SetLook }) {
  const ring = ma.cam_ring;
  return (
    <>
      <SwitchRow
        label="Ring"
        on={ring !== null}
        onChange={(v) => set({ cam_ring: v ? DEFAULT_RING : null })}
      />
      {ring && (
        <>
          <Slider
            min={RING_WIDTH_SLIDER.min}
            max={RING_WIDTH_SLIDER.max}
            step={RING_WIDTH_SLIDER.step}
            value={ring.width}
            onChange={(width) => set({ cam_ring: { ...ring, width } })}
            label="Ring width"
            formatValue={(v) => `${(v * 100).toFixed(1)}%`}
          />
          <Colors
            label="Ring colour"
            value={ring.color}
            options={RING_COLOURS}
            onChange={(color) => set({ cam_ring: { ...ring, color } })}
          />
        </>
      )}
    </>
  );
}

export function CameraTuning({
  mode,
  ma,
  set,
  zoom,
  setZoom,
}: {
  mode: ModeKey;
  ma: ModeAppearance;
  set: SetLook;
  zoom: ZoomSettings;
  setZoom: (patch: Partial<ZoomSettings>) => void;
}) {
  return (
    <>
      <Segmented
        value={ma.cam_aspect}
        options={ASPECTS.map(([value]) => ({ value, label: value === "wide" ? "Wide" : "Even sides" }))}
        onChange={(cam_aspect) => set({ cam_aspect })}
        ariaLabel="Proportions"
      />
      {(["cam_margin_x", "cam_margin_y"] as const)
        .filter((k) => MODE_SLIDERS[mode].includes(k))
        .map((k) => (
          <Slider
            key={k}
            min={SLIDERS[k].min}
            max={SLIDERS[k].max}
            step={SLIDERS[k].step}
            value={ma[k]}
            onChange={(v) => set({ [k]: v })}
            label={NAMES[k]}
            formatValue={pct}
          />
        ))}
      <SwitchRow
        label="Shrink while zoomed"
        hint="Makes room for the zoom"
        on={zoom.camera_shrink}
        onChange={(camera_shrink) => setZoom({ camera_shrink })}
      />
      {zoom.camera_shrink && (
        <Slider
          min={30}
          max={100}
          step={2}
          value={Math.round(zoom.camera_shrink_min * 100)}
          onChange={(v) => setZoom({ camera_shrink_min: v / 100 })}
          label="Size while zoomed"
          formatValue={(v) => `${Math.round(v)}%`}
        />
      )}
    </>
  );
}
