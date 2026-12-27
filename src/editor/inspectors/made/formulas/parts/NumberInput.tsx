import { useEffect, useState } from "react";

// A number that is typed: kept when it is left or with Enter, and put back when it is none.
export function NumberInput({
  label,
  value,
  whole = false,
  onChange,
}: {
  label: string;
  value: number;
  whole?: boolean;
  onChange: (v: number) => void;
}) {
  const [draft, setDraft] = useState<string | null>(null);
  useEffect(() => setDraft(null), [value]);
  const leave = () => {
    const v = Number((draft ?? "").replace(",", ".") || NaN);
    setDraft(null);
    const next = whole ? Math.round(v) : v;
    if (Number.isFinite(next) && next !== value) onChange(next);
  };
  return (
    <label className="e-worded">
      {label}
      <input
        className="e-input"
        inputMode="decimal"
        aria-label={label}
        value={draft ?? String(value)}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={leave}
        onKeyDown={(e) => {
          e.stopPropagation();
          if (e.key === "Enter") e.currentTarget.blur();
          if (e.key === "Escape") setDraft(null);
        }}
      />
    </label>
  );
}
