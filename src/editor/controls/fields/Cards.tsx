import { useId, useRef, type DOMAttributes, type KeyboardEvent, type ReactNode } from "react";
import { motion, useReducedMotion } from "motion/react";
import { QUICK, SOFT } from "../springs";
import { segmentedNextIndex } from "./Segmented";

export interface CardOption<T extends string> {
  value: T;
  label: string;
  art: ReactNode;
  title?: string;
  grip?: Pick<
    DOMAttributes<HTMLElement>,
    "onPointerDown" | "onPointerMove" | "onPointerUp" | "onPointerCancel" | "onClickCapture"
  >;
}

export function Cards<T extends string>({
  label,
  options,
  value,
  onChange,
  cols = 3,
  bare = false,
  ring,
  tail,
}: {
  label: string;
  options: readonly CardOption<T>[];
  value: T | null;
  onChange: (v: T) => void;
  cols?: number;
  bare?: boolean;
  ring?: string;
  tail?: ReactNode;
}) {
  const uid = useId();
  const still = useReducedMotion();
  const wrap = useRef<HTMLDivElement>(null);
  const at = options.findIndex((o) => o.value === value);
  const onKeyDown = (e: KeyboardEvent) => {
    const next = segmentedNextIndex(e.key, at, options.length);
    if (next === null) return;
    e.preventDefault();
    onChange(options[next].value);
    wrap.current?.querySelectorAll<HTMLButtonElement>("button")[next]?.focus();
  };
  return (
    <div
      ref={wrap}
      className={bare ? "e-cards bare" : "e-cards"}
      data-name={label}
      role="radiogroup"
      aria-label={label}
      style={{ gridTemplateColumns: `repeat(${cols}, minmax(0, 1fr))` }}
      onKeyDown={onKeyDown}
    >
      {options.map((o, i) => {
        const on = i === at;
        return (
          <motion.button
            key={o.value}
            type="button"
            role="radio"
            aria-checked={on}
            aria-label={bare ? o.label : undefined}
            title={o.title ?? (bare ? o.label : undefined)}
            tabIndex={on || (at < 0 && i === 0) ? 0 : -1}
            whileTap={still ? undefined : { scale: 0.95 }}
            transition={QUICK}
            onClick={() => onChange(o.value)}
            {...o.grip}
          >
            <span className="e-card-art">
              {o.art}
              {on && <motion.b layoutId={still ? undefined : (ring ?? `${uid}-ring`)} transition={SOFT} />}
            </span>
            {!bare && <span className="e-card-name">{o.label}</span>}
          </motion.button>
        );
      })}
      {tail}
    </div>
  );
}
