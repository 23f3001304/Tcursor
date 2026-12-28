import { motion, useReducedMotion } from "motion/react";
import { IconCheck } from "@tabler/icons-react";
import { NONE, SOFT } from "../../../controls/springs";
import type { Plan } from "../../../director/plan/usePlan";
import { SketchCard } from "./SketchCard";

export function DoingCard({ plan }: { plan: Plan }) {
  const lines = plan.doing;
  const still = useReducedMotion();
  return (
    <>
      <SketchCard pages={plan.sketch} />
      <ol role="status">
        {lines.map((line, k) => (
          <motion.li
            key={`${line}-${lines.length - k}`}
            className={k === lines.length - 1 ? "now" : undefined}
            initial={still || k < lines.length - 1 ? false : { opacity: 0, y: 6 }}
            animate={{ opacity: 1, y: 0 }}
            transition={still ? NONE : SOFT}
          >
            <span className="ic">
              {k === lines.length - 1 ? <i /> : <IconCheck size={14} stroke={2.2} />}
            </span>
            {line}
          </motion.li>
        ))}
      </ol>
    </>
  );
}
