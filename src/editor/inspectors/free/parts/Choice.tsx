import { Picker, Segmented } from "../../../controls/Controls";
import type { Option } from "../model/options";

export const Choice = <T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: T;
  options: Option<T>[];
  onChange: (v: T) => unknown;
}) => (
  <div className="e-choice">
    <span>{label}</span>
    <Segmented value={value} options={options} onChange={(v) => void onChange(v)} ariaLabel={label} />
  </div>
);

// The list form of the same: its name and what is chosen in one row.
export const Pick = <T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: T;
  options: Option<T>[];
  onChange: (v: T) => unknown;
}) => (
  <Picker
    value={value}
    options={options}
    onChange={(v) => void onChange(v)}
    ariaLabel={label}
    label={`${label}: ${options.find((o) => o.value === value)?.label ?? value}`}
  />
);
