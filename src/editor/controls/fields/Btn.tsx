import type { ReactNode } from "react";
import { motion, useReducedMotion } from "motion/react";
import { QUICK } from "../springs";

export function Btn({
  icon,
  children,
  kind = "",
  label,
  title,
  pressed,
  disabled,
  onClick,
}: {
  icon?: ReactNode;
  children?: ReactNode;
  kind?: string;
  label?: string;
  title?: string;
  pressed?: boolean;
  disabled?: boolean;
  onClick?: (e: React.MouseEvent<HTMLButtonElement>) => void;
}) {
  const still = useReducedMotion();
  return (
    <motion.button
      type="button"
      className={`e-btn ${kind}${children ? "" : " sq"}`}
      aria-label={label}
      aria-pressed={pressed}
      title={title ?? label}
      disabled={disabled}
      whileTap={still || disabled ? undefined : { scale: 0.94 }}
      transition={QUICK}
      onClick={onClick}
    >
      {icon}
      {children}
    </motion.button>
  );
}
