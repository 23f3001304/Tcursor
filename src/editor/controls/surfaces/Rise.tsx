import type { ReactNode } from "react";
import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { SOFT } from "../springs";

const GROUP = { on: { transition: { staggerChildren: 0.03 } } };
const ITEM = {
  off: { opacity: 0, y: 12, filter: "blur(6px)" },
  on: { opacity: 1, y: 0, filter: "blur(0px)", transition: SOFT, transitionEnd: { filter: "none" } },
};
const LEAVE = { opacity: 0, filter: "blur(4px)", transition: { duration: 0.09 } };

export function Rise({ id, children, className }: { id: string; children: ReactNode; className?: string }) {
  const still = useReducedMotion();
  return (
    <AnimatePresence mode="popLayout" initial={false}>
      <motion.div
        key={id}
        className={className}
        initial={still ? false : "off"}
        animate="on"
        exit={still ? { opacity: 0, transition: { duration: 0 } } : LEAVE}
        variants={GROUP}
      >
        {children}
      </motion.div>
    </AnimatePresence>
  );
}

export const Item = ({ children, className }: { children: ReactNode; className?: string }) => (
  <motion.div className={className ? `e-group ${className}` : "e-group"} variants={ITEM}>
    {children}
  </motion.div>
);
