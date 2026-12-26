import { motion, useReducedMotion } from "motion/react";
import { NONE, QUICK } from "../springs";

export function Switch({
  on,
  onChange,
  ariaLabel,
  disabled,
  title,
}: {
  on: boolean;
  onChange: (v: boolean) => void;
  ariaLabel?: string;
  disabled?: boolean;
  title?: string;
}) {
  const still = useReducedMotion();
  return (
    <button
      type="button"
      className={`sw ${on ? "on" : ""}`}
      role="switch"
      aria-checked={on}
      aria-label={ariaLabel}
      title={title}
      disabled={disabled}
      onClick={() => onChange(!on)}
    >
      <motion.span
        className="sw-thumb"
        initial={false}
        animate={{ x: on ? 14 : 0 }}
        transition={still ? NONE : QUICK}
      />
    </button>
  );
}

export function SwitchRow({
  label,
  hint,
  ...rest
}: {
  label: string;
  hint?: string;
  on: boolean;
  onChange: (v: boolean) => void;
  disabled?: boolean;
  title?: string;
}) {
  return (
    <label className={`e-swrow${rest.disabled ? " off" : ""}`} data-name={label}>
      <span>
        {label}
        {hint && <small>{hint}</small>}
      </span>
      <Switch ariaLabel={label} {...rest} />
    </label>
  );
}
