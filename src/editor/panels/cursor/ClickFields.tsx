import type { ClickFxSettings, ClickFxStyle, VideoFxMode } from "../../../hud/settings/settings";
import { Colors, Picker, Shelf, Slider, type NamedColor } from "../../controls/Controls";
import { Arrow } from "./Arrow";

const STYLES: { value: ClickFxStyle; label: string }[] = [
  { value: "none", label: "None" },
  { value: "ripple", label: "Ripple" },
  { value: "pulse", label: "Pulse" },
  { value: "glow", label: "Glow" },
  { value: "shockwave", label: "Wave" },
  { value: "particles", label: "Sparks" },
  { value: "neon", label: "Neon" },
];

const COLOURS: NamedColor[] = [
  { name: "White", rgb: [255, 255, 255] },
  { name: "Blue", rgb: [59, 130, 246] },
  { name: "Amber", rgb: [245, 158, 11] },
  { name: "Red", rgb: [239, 68, 68] },
];

const HELD: { value: VideoFxMode; label: string }[] = [
  { value: "nebulawash", label: "Colour wash" },
  { value: "cinematicdim", label: "Dimmed edges" },
  { value: "screenfocus", label: "Blurred edges" },
  { value: "colorpop", label: "Stronger colour" },
];

const OPTIONS = STYLES.map((s) => ({
  ...s,
  art: (
    <span className="e-click">
      <i className={`e-ring r-${s.value}`} />
      <Arrow size={17} />
    </span>
  ),
}));

export const clickStyleOf = (c: ClickFxSettings): ClickFxStyle => (c.enabled ? c.style : "none");

type Set = (patch: Partial<ClickFxSettings>) => void;

export const ClickShelf = ({ clicks, set }: { clicks: ClickFxSettings; set: Set }) => (
  <Shelf
    label="When you click"
    many="click effects"
    cols={4}
    count={4}
    options={OPTIONS}
    value={clickStyleOf(clicks)}
    onChange={(v) => set({ enabled: true, style: v as ClickFxStyle })}
  />
);

export function ClickTuning({ clicks, set }: { clicks: ClickFxSettings; set: Set }) {
  if (clickStyleOf(clicks) === "none") return null;
  return (
    <>
      <Colors
        label="Click colour"
        value={clicks.color}
        options={COLOURS}
        onChange={(color) => set({ color })}
      />
      <Slider
        min={20}
        max={100}
        step={5}
        value={Math.round(clicks.intensity * 100)}
        onChange={(v) => set({ intensity: v / 100 })}
        label="Click strength"
        formatValue={(v) => `${Math.round(v)}%`}
      />
    </>
  );
}

export const HeldEffect = ({ clicks, set }: { clicks: ClickFxSettings; set: Set }) => (
  <Picker
    value={clicks.video_fx_mode}
    options={HELD}
    onChange={(video_fx_mode) => set({ video_fx_mode })}
    ariaLabel="Effect while the effect key is held"
    label={`Effect key: ${HELD.find((h) => h.value === clicks.video_fx_mode)?.label}`}
  />
);
