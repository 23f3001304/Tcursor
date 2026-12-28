import type { CaptionPos, CaptionStyle } from "../../../hud/settings/settings";
import { Colors, Segmented, Slider, type NamedColor } from "../../controls/Controls";
import {
  ANIMATIONS,
  ANIM_MS_MAX,
  ANIM_MS_STEP,
  HIGHLIGHT_COLORS,
  LINE_PCT_MAX,
  LINE_PCT_MIN,
  LINE_PCT_STEP,
  PILL_COLORS,
  TEXT_COLORS,
  captionLinePct,
} from "./captionLook";
import { litColor } from "../../stage/fx/captionLit";

const POSITIONS: { value: CaptionPos; label: string }[] = [
  { value: "top", label: "Top" },
  { value: "bottom", label: "Bottom" },
];

export function CaptionTuning({
  style,
  accent,
  set,
}: {
  style: CaptionStyle;
  accent: NamedColor["rgb"];
  set: (patch: Partial<CaptionStyle>) => void;
}) {
  return (
    <>
      <Slider
        min={LINE_PCT_MIN}
        max={LINE_PCT_MAX}
        step={LINE_PCT_STEP}
        value={captionLinePct(style)}
        onChange={(font_pct) => set({ font_pct })}
        label="Text size"
        formatValue={(v) => `${v.toFixed(1)}%`}
      />
      <Segmented
        value={style.position}
        options={POSITIONS}
        onChange={(position) => set({ position })}
        ariaLabel="Position"
      />
      <Colors
        label="Text"
        value={style.text_color}
        options={TEXT_COLORS}
        onChange={(text_color) => set({ text_color })}
      />
      {style.highlight && (
        <Colors
          label="Spoken word"
          value={litColor(style, accent)}
          options={HIGHLIGHT_COLORS}
          onChange={(highlight_color) => set({ highlight_color })}
        />
      )}
      {style.pill && (
        <>
          <Colors
            label="Box"
            value={style.pill_color}
            options={PILL_COLORS}
            onChange={(pill_color) => set({ pill_color })}
          />
          <Slider
            min={0}
            max={100}
            step={1}
            value={style.pill_alpha}
            onChange={(v) => set({ pill_alpha: Math.round(v) })}
            label="Box strength"
            formatValue={(v) => `${Math.round(v)}%`}
          />
        </>
      )}
      <h3>Appears</h3>
      <Segmented
        value={style.animation}
        options={ANIMATIONS}
        onChange={(animation) => set({ animation })}
        ariaLabel="Appears"
      />
      {style.animation !== "none" && (
        <Slider
          min={0}
          max={ANIM_MS_MAX}
          step={ANIM_MS_STEP}
          value={style.animation_ms}
          onChange={(v) => set({ animation_ms: Math.round(v) })}
          label="Time it takes"
          formatValue={(v) => `${(v / 1000).toFixed(2)} s`}
        />
      )}
    </>
  );
}
