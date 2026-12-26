import { useState } from "react";
import { clock, parseClock } from "../../util/clock";

export function TimeField({
  label,
  value,
  onChange,
  digits = 1,
}: {
  label: string;
  value: number;
  onChange: (ms: number) => void;
  digits?: 1 | 2;
}) {
  const [text, setText] = useState<string | null>(null);
  const shown = clock(value, digits);
  const commit = () => {
    const ms = text === null || text === shown ? null : parseClock(text);
    if (ms !== null) onChange(ms);
    setText(null);
  };
  return (
    <label className="e-time-field" data-name={label}>
      <span>{label}</span>
      <input
        type="text"
        value={text ?? shown}
        onFocus={(e) => {
          const el = e.currentTarget;
          setText(shown);
          requestAnimationFrame(() => el.select());
        }}
        onChange={(e) => setText(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === "Enter") e.currentTarget.blur();
          else if (e.key === "Escape") {
            e.stopPropagation();
            setText(null);
          }
        }}
      />
    </label>
  );
}
