import type { GradePreset, GradeSettings } from "../../../hud/settings/settings";
import { Btn, Cards, Disclosure, Item, Slider } from "../../controls/Controls";
import { seedOf } from "../../stage/grade/gradeParams";

const LOOKS: { value: GradePreset; label: string; filter: string }[] = [
  { value: "none", label: "None", filter: "none" },
  { value: "cinematic", label: "Cinematic", filter: "contrast(1.14) saturate(.82) sepia(.14)" },
  { value: "noir", label: "Noir", filter: "grayscale(1) contrast(1.25)" },
  { value: "vintage", label: "Vintage", filter: "sepia(.42) contrast(.94)" },
  { value: "frost", label: "Frost", filter: "hue-rotate(-14deg) saturate(.85) brightness(1.08)" },
  { value: "golden", label: "Golden", filter: "sepia(.3) saturate(1.4)" },
  { value: "midnight", label: "Midnight", filter: "brightness(.78) saturate(.75) hue-rotate(12deg)" },
  { value: "vivid", label: "Vivid", filter: "saturate(1.55) contrast(1.08)" },
  { value: "dreamy", label: "Dreamy", filter: "brightness(1.12) contrast(.88) saturate(1.1)" },
];

export const NO_GRADE: GradeSettings = { preset: "none", exposure: 0, contrast: 1, vignette: 0 };

const EPS = 1e-6;

export function hasDrifted(g: GradeSettings): boolean {
  if (g.preset === "none") return false;
  const [exposure, contrast, vignette] = seedOf(g.preset);
  return (
    Math.abs(g.exposure - exposure) > EPS ||
    Math.abs(g.contrast - contrast) > EPS ||
    Math.abs(g.vignette - vignette) > EPS
  );
}

export function LookFields({
  grade,
  picture,
  onChange,
}: {
  grade: GradeSettings;
  picture: string;
  onChange: (next: GradeSettings) => void;
}) {
  const pick = (preset: GradePreset) => {
    const [exposure, contrast, vignette] = seedOf(preset);
    onChange({ preset, exposure, contrast, vignette });
  };
  const set = (patch: Partial<GradeSettings>) => onChange({ ...grade, ...patch });
  return (
    <>
      <Item>
        <h3>Colour look</h3>
        <Cards
          label="Colour look"
          options={LOOKS.map((l) => ({
            value: l.value,
            label: l.label,
            art: <span className="e-card-pic" style={{ backgroundImage: picture, filter: l.filter }} />,
          }))}
          value={hasDrifted(grade) ? null : grade.preset}
          onChange={pick}
        />
      </Item>
      <Item>
        <Disclosure id="effects">
          <Slider
            min={-2}
            max={2}
            step={0.05}
            value={grade.exposure}
            onChange={(exposure) => set({ exposure })}
            label="Brightness"
            formatValue={(v) => `${v > 0 ? "+" : ""}${v.toFixed(2)}`}
          />
          <Slider
            min={0.5}
            max={1.8}
            step={0.02}
            value={grade.contrast}
            onChange={(contrast) => set({ contrast })}
            label="Contrast"
            formatValue={(v) => `${Math.round(v * 100)}%`}
          />
          <Slider
            min={0}
            max={100}
            step={1}
            value={Math.round(grade.vignette * 100)}
            onChange={(v) => set({ vignette: v / 100 })}
            label="Dark edges"
            formatValue={(v) => `${Math.round(v)}%`}
          />
          <Btn kind="soft" onClick={() => onChange(NO_GRADE)}>
            Reset colours
          </Btn>
        </Disclosure>
      </Item>
    </>
  );
}
