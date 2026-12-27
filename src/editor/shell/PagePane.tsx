import { useLayoutEffect, useRef, type ReactNode } from "react";
import { motion, useReducedMotion } from "motion/react";
import { Rise } from "../controls/Controls";
import { SOFT } from "../controls/springs";

export function PagePane({
  id,
  title,
  icon,
  aside,
  drag,
  children,
}: {
  id: string;
  title: ReactNode;
  icon?: ReactNode;
  aside?: ReactNode;
  drag?: boolean;
  children: ReactNode;
}) {
  const still = useReducedMotion();
  const hold = drag ? { "data-tauri-drag-region": true } : {};
  const roll = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (roll.current) roll.current.scrollTop = 0;
  }, [id]);
  return (
    <div className="e-page">
      <div className="e-page-head" {...hold}>
        <motion.h2
          key={id}
          {...hold}
          initial={still ? false : { opacity: 0, x: -10 }}
          animate={{ opacity: 1, x: 0 }}
          transition={SOFT}
        >
          {icon}
          {title}
        </motion.h2>
        {aside}
      </div>
      <div className="e-roll" ref={roll}>
        <Rise id={id}>{children}</Rise>
      </div>
    </div>
  );
}
