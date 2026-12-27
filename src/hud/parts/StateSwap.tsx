import type { ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";

const ARRIVE = { delay: 0.1, duration: 0.18, ease: "easeOut" as const };
const LEAVE = { duration: 0.13, ease: "easeOut" as const };

// The card and the pill lie on each other in the same glass, so one fades into the other.
export function StateSwap({ take, idle, pill }: { take: boolean; idle: ReactNode; pill: ReactNode }) {
  return (
    <AnimatePresence initial={false}>
      <motion.div
        key={take ? "take" : "idle"}
        className="swap"
        initial={{ opacity: 0 }}
        animate={{ opacity: 1, transition: ARRIVE }}
        exit={{ opacity: 0, pointerEvents: "none", transition: LEAVE }}
      >
        {take ? pill : idle}
      </motion.div>
    </AnimatePresence>
  );
}
