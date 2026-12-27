import { useId, useRef } from "react";
import { motion, useReducedMotion } from "motion/react";

export function segmentedNextIndex(key: string, index: number, length: number): number | null {
  if (length === 0) return null;
  const at = index < 0 ? 0 : index;
  switch (key) {
    case "ArrowRight":
    case "ArrowDown":
      return (at + 1) % length;
    case "ArrowLeft":
    case "ArrowUp":
      return (at - 1 + length) % length;
    case "Home":
      return 0;
    case "End":
      return length - 1;
    default:
      return null;
  }
}

export function Segmented<T extends string>({
  value,
  options,
  onChange,
  ariaLabel,
  columns,
  lead,
}: {
  value: T;
  options: { value: T; label: string; title?: string }[];
  onChange: (v: T) => void;
  ariaLabel?: string;
  columns?: number;
  // The row that is not full stands first, for choices that come before the others.
  lead?: boolean;
}) {
  const uid = useId();
  const still = useReducedMotion();
  const wrap = useRef<HTMLDivElement>(null);
  const index = options.findIndex((o) => o.value === value);

  const onKeyDown = (e: React.KeyboardEvent) => {
    const next = segmentedNextIndex(e.key, index, options.length);
    if (next === null) return;
    e.preventDefault();
    onChange(options[next].value);
    wrap.current?.querySelectorAll<HTMLButtonElement>("button")[next]?.focus();
  };

  // A row that is not full shares the width, so the choices never leave a hole.
  const over = columns ? options.length % columns : 0;
  const short = (i: number) => (lead ? i < over : i >= options.length - over);
  const wide = (i: number) => (short(i) ? columns : over);
  return (
    <div
      ref={wrap}
      className="e-segmented"
      role="radiogroup"
      aria-label={ariaLabel}
      data-name={ariaLabel}
      style={
        columns
          ? { display: "grid", gridTemplateColumns: `repeat(${columns * (over || 1)}, 1fr)` }
          : undefined
      }
      onKeyDown={onKeyDown}
    >
      {options.map((o, i) => {
        const on = o.value === value;
        return (
          <button
            key={o.value}
            type="button"
            role="radio"
            aria-checked={on}
            title={o.title ?? o.label}
            tabIndex={on || (index < 0 && o === options[0]) ? 0 : -1}
            className={`e-segment${on ? " on" : ""}`}
            style={over ? { gridColumn: `span ${wide(i)}` } : undefined}
            onClick={() => onChange(o.value)}
          >
            {on && (
              <motion.span
                className="e-segment-slot"
                layoutId={still ? undefined : `${uid}-slot`}
                transition={{ type: "spring", stiffness: 500, damping: 30 }}
              />
            )}
            <span className="e-segment-label">{o.label}</span>
          </button>
        );
      })}
    </div>
  );
}
