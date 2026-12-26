import { Segmented } from "./Segmented";

const CUSTOM = "custom";

export function Presets<T extends string>({
  value,
  options,
  onPick,
  ariaLabel,
}: {
  value: T | null;
  options: { value: T; label: string; title?: string }[];
  onPick: (v: T) => void;
  ariaLabel: string;
}) {
  const own = { value: CUSTOM, label: "Custom", title: "Your own values, set under Fine-tune" };
  return (
    <Segmented<string>
      value={value ?? CUSTOM}
      options={value === null ? [...options, own] : options}
      onChange={(v) => {
        const preset = options.find((o) => o.value === v);
        if (preset) onPick(preset.value);
      }}
      ariaLabel={ariaLabel}
    />
  );
}
