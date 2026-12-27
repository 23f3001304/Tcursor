import type { Num } from "../../../../shared/art/types";
import { movesItself, restOf } from "../../../../shared/art/read/parts";
import { Btn, Slider } from "../../../controls/Controls";

// A number of a part. One that is a formula or keys says so, and is only replaced when that is asked for.
export function ByHand({
  label,
  value,
  usual,
  n,
  min,
  max,
  step = 1,
  show,
  onChange,
}: {
  label: string;
  value: Num | undefined;
  usual: number;
  // How many copies of the part there are, for a formula that shares the room between them.
  n: number;
  min: number;
  max: number;
  step?: number;
  show: (v: number) => string;
  onChange: (v: number) => void;
}) {
  const now = restOf(value, usual, n);
  if (movesItself(value))
    return (
      <div className="e-itself" data-name={label}>
        <span>
          {label}
          <small>Moves by itself</small>
        </span>
        <Btn kind="soft" label={`Set ${label.toLowerCase()} by hand`} onClick={() => onChange(now)}>
          Set by hand
        </Btn>
      </div>
    );
  return (
    <Slider
      min={Math.min(min, now)}
      max={Math.max(max, now)}
      step={step}
      value={now}
      usual={usual}
      onChange={onChange}
      label={label}
      formatValue={show}
    />
  );
}
