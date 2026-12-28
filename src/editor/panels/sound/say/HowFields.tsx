import type { Say } from "../../../../shared/sound/types";
import { Slider } from "../../../controls/Controls";

const [SLOWEST, FASTEST] = [60, 160];
const paceText = (v: number): string =>
  v === 100 ? "As it speaks" : `${Math.abs(v - 100)}% ${v < 100 ? "slower" : "faster"}`;

// How something is said: the words only where the voice understands them.
export function HowFields({
  of,
  told,
  onChange,
}: {
  of: Say;
  told: boolean;
  onChange: (change: Partial<Say>) => void;
}) {
  return (
    <>
      {told && (
        <input
          className="e-input"
          aria-label="How it is said"
          placeholder="How, such as calm and close"
          maxLength={200}
          value={of.how ?? ""}
          onChange={(e) => onChange({ how: e.target.value || undefined })}
          onKeyDown={(e) => e.stopPropagation()}
        />
      )}
      <Slider
        min={SLOWEST}
        max={FASTEST}
        step={5}
        value={Math.round((of.pace ?? 1) * 100)}
        onChange={(v) => onChange({ pace: v === 100 ? undefined : v / 100 })}
        label="Pace"
        formatValue={paceText}
        usual={100}
      />
    </>
  );
}
