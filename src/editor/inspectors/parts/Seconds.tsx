import { Slider } from "../../controls/Controls";

const LONGEST_MS = 4000;
const STEP_S = 0.05;

export function Seconds({
  label,
  ms,
  max = LONGEST_MS,
  none = "None",
  onChange,
}: {
  label: string;
  ms: number;
  max?: number;
  none?: string;
  onChange: (ms: number) => void;
}) {
  return (
    <Slider
      min={0}
      max={Math.max(STEP_S, max, ms) / 1000}
      step={STEP_S}
      value={ms / 1000}
      onChange={(v) => onChange(Math.round(v * 1000))}
      label={label}
      formatValue={(v) => (v > 0 ? `${v.toFixed(2)} s` : none)}
    />
  );
}
