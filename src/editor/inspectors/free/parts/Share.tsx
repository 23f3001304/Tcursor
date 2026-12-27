import { Slider } from "../../../controls/Controls";
import { pct } from "../../parts/item";

export const Share = ({
  label,
  value,
  min = 0,
  max = 1,
  usual,
  disabled,
  onChange,
}: {
  label: string;
  value: number;
  min?: number;
  max?: number;
  usual?: number;
  disabled?: boolean;
  onChange: (v: number) => unknown;
}) => (
  <Slider
    min={Math.round(Math.min(min, value) * 100)}
    max={Math.round(Math.max(max, value) * 100)}
    step={1}
    value={Math.round(value * 100)}
    usual={usual === undefined ? undefined : usual * 100}
    onChange={(v) => void onChange(v / 100)}
    disabled={disabled}
    label={label}
    formatValue={pct}
  />
);
