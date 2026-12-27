import { useEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent } from "react";
import { motion, useReducedMotion, useSpring, useTransform } from "motion/react";
import { debounce } from "../../util/debounce";
import { shouldClearOverride } from "../../util/overrideClear";
import { sliderKeyValue, snapToStep } from "./sliderMath";
import { SliderValue } from "./SliderValue";
import { useGrip } from "./useGrip";

const COMMIT_DEBOUNCE_MS = 80;
const TYPE_SLOP_PX = 4;
const PULL_MAX_PX = 14;

export function Slider({
  value,
  min,
  max,
  step = 0.01,
  onChange,
  disabled = false,
  ariaLabel,
  label,
  formatValue,
  usual,
}: {
  value: number;
  min: number;
  max: number;
  step?: number;
  onChange: (v: number) => void;
  disabled?: boolean;
  ariaLabel?: string;
  label?: string;
  formatValue?: (v: number) => string;
  usual?: number;
}) {
  const box = useRef<HTMLDivElement>(null);
  const still = useReducedMotion();
  const [draft, setDraft] = useState<number | null>(null);
  const [held, setHeld] = useState(false);
  const pressX = useRef<number | null>(null);
  const settled = useRef(value);
  const latest = useRef(onChange);
  latest.current = onChange;
  const [commit] = useState(() => debounce((v: number) => latest.current(v), COMMIT_DEBOUNCE_MS));

  useEffect(() => {
    if (shouldClearOverride(held, draft !== null, value, settled.current)) setDraft(null);
  }, [value, held, draft]);
  useEffect(() => () => commit.flush(), [commit]);

  const shown = draft ?? value;
  const share = (v: number) => Math.max(0, Math.min(1, (v - min) / (max - min)));
  const zero = min < 0 && max > 0 ? share(0) : 0;
  const at = useSpring(share(shown), { stiffness: 900, damping: 60 });
  const pull = useSpring(0, { stiffness: 420, damping: 24 });
  useEffect(() => {
    if (still) at.jump(share(shown));
    else at.set(share(shown));
  }, [shown, min, max, still]); // eslint-disable-line react-hooks/exhaustive-deps
  const left = useTransform(at, (v) => `${Math.min(zero, v) * 100}%`);
  const width = useTransform(at, (v) => `${Math.abs(v - zero) * 100}%`);
  const text = formatValue ? formatValue(shown) : String(shown);
  const grip = useGrip(box, at, `${label ?? ""} ${text}`);
  const stretch = useTransform(pull, (v) => 1 + Math.abs(v) / 240);
  const origin = useTransform(pull, (v): string => (v < 0 ? "100% 50%" : "0% 50%"));

  const slideTo = (clientX: number) => {
    const r = box.current!.getBoundingClientRect();
    const x = clientX - r.left;
    if (!still)
      pull.set(x < 0 ? Math.max(-PULL_MAX_PX, x / 6) : Math.min(PULL_MAX_PX, Math.max(0, x - r.width) / 6));
    const v = snapToStep(min + (x / Math.max(1, r.width)) * (max - min), min, max, step);
    setDraft(v);
    commit(v);
  };
  const start = (e: PointerEvent) => {
    box.current!.setPointerCapture(e.pointerId);
    settled.current = value;
    pressX.current = null;
    setHeld(true);
    slideTo(e.clientX);
  };
  const down = (e: PointerEvent) => {
    const target = e.target as HTMLElement;
    if (disabled || e.button !== 0 || target.tagName === "INPUT") return;
    if (target.closest(".e-val")) pressX.current = e.clientX;
    else start(e);
  };
  const move = (e: PointerEvent) => {
    if (held) slideTo(e.clientX);
    else if (pressX.current !== null && Math.abs(e.clientX - pressX.current) > TYPE_SLOP_PX) start(e);
  };
  const end = () => {
    pressX.current = null;
    if (!held) return;
    setHeld(false);
    pull.set(0);
    commit.flush();
  };
  const commitNow = (next: number) => {
    settled.current = value;
    setDraft(next);
    commit.cancel();
    latest.current(next);
  };
  const back = (e: MouseEvent) => {
    if (usual === undefined || disabled || (e.target as HTMLElement).closest(".e-val, input")) return;
    commitNow(usual);
  };
  const onKeyDown = (e: KeyboardEvent) => {
    const next = disabled ? null : sliderKeyValue(e.key, shown, min, max, step);
    if (next === null) return;
    e.preventDefault();
    e.stopPropagation();
    commitNow(next);
  };

  return (
    <motion.div
      ref={box}
      className={`e-slide${held ? " held" : ""}${disabled ? " off" : ""}${label ? "" : " bare"}`}
      data-name={label ?? ariaLabel}
      style={{ scaleX: stretch, transformOrigin: origin }}
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={end}
      onPointerCancel={end}
      onLostPointerCapture={end}
      onDoubleClick={back}
    >
      <div
        className="e-slide-track"
        role="slider"
        aria-label={ariaLabel ?? label}
        aria-valuemin={min}
        aria-valuemax={max}
        aria-valuenow={shown}
        aria-valuetext={formatValue?.(shown)}
        aria-disabled={disabled || undefined}
        title={usual === undefined ? undefined : "Double click to put it back"}
        tabIndex={disabled ? -1 : 0}
        onKeyDown={onKeyDown}
      >
        <motion.i style={{ left, width }}>
          <motion.b style={{ opacity: grip }} />
        </motion.i>
      </div>
      {label && (
        <SliderValue
          label={label}
          value={shown}
          text={text}
          min={min}
          max={max}
          step={step}
          disabled={disabled}
          onCommit={commitNow}
        />
      )}
    </motion.div>
  );
}
