import { motion, useReducedMotion } from "motion/react";
import { NONE, QUICK } from "../../controls/springs";

const PLAY = ["M7.5 5.2L13 8.6L13 15.4L7.5 18.8Z", "M13 8.6L18.6 12L18.6 12L13 15.4Z"];
const PAUSE = ["M7 5.5L10 5.5L10 18.5L7 18.5Z", "M14 5.5L17 5.5L17 18.5L14 18.5Z"];

export function PlayMark({ playing }: { playing: boolean }) {
  const still = useReducedMotion();
  return (
    <svg
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="currentColor"
      stroke="currentColor"
      strokeWidth="1.4"
      strokeLinejoin="round"
      aria-hidden
    >
      {(playing ? PAUSE : PLAY).map((d, i) => (
        <motion.path key={i} initial={false} animate={{ d }} transition={still ? NONE : QUICK} />
      ))}
    </svg>
  );
}
