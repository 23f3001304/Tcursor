import { AnimatePresence, motion } from "motion/react";

const FADE = {
  initial: { opacity: 0 },
  animate: { opacity: 1 },
  exit: { opacity: 0 },
  transition: { duration: 0.1 },
};

export function StageGuides({ x, y }: { x: number | null; y: number | null }) {
  return (
    <AnimatePresence>
      {x !== null && <motion.i key="x" className="e-guide x" style={{ left: `${x * 100}%` }} {...FADE} />}
      {y !== null && <motion.i key="y" className="e-guide y" style={{ top: `${y * 100}%` }} {...FADE} />}
    </AnimatePresence>
  );
}
