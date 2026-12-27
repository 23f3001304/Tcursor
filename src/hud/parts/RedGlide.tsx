import { useState } from "react";
import { motion, useMotionValueEvent, useTransform, type MotionValue } from "motion/react";
import type { Phase } from "../flow/useRecordingFlow";
import { CARD, CARD_H, PILL_H } from "../window/hudSize";

const CARD_R = 14;
const STOP = { edge: 8, size: 42, square: 13.4, corner: 2.6 };
const DOT = 12;
const LABEL_W = 60;

// Whether the red button is on its way between Record and Stop. Only a start and a start that failed
// send it: after a take there is no red button to come back from.
export function useRedGlide(phase: Phase, glass: MotionValue<number>): boolean {
  const [was, setWas] = useState(phase);
  const [end, setEnd] = useState<number | null>(null);
  if (phase !== was) {
    setWas(phase);
    if (phase === "starting") setEnd(PILL_H);
    else if (was === "starting" && phase === "idle") setEnd(CARD_H);
    else if (phase !== "recording") setEnd(null);
  }
  useMotionValueEvent(glass, "change", (h) => {
    if (h === end) setEnd(null);
  });
  return end !== null;
}

// One red shape for the way: it hangs on the lower right corner of the glass and follows its height.
export function RedGlide({ glass }: { glass: MotionValue<number> }) {
  const at = [PILL_H, CARD_H];
  const right = useTransform(glass, at, [STOP.edge, CARD.pad]);
  const bottom = useTransform(glass, at, [(PILL_H - STOP.size) / 2, CARD.pad]);
  const width = useTransform(glass, at, [STOP.size, CARD.w - CARD.pad * 2]);
  const height = useTransform(glass, at, [STOP.size, CARD.record]);
  const borderRadius = useTransform(glass, at, [STOP.size / 2, CARD_R]);
  const dot = useTransform(glass, at, [STOP.square, DOT]);
  const dotRadius = useTransform(glass, at, [STOP.corner, DOT / 2]);
  const ring = useTransform(glass, at, [
    "0 0 0 0px rgb(255 255 255 / 0)",
    "0 0 0 4px rgb(255 255 255 / .24)",
  ]);
  // With its unit: the animation library knows none for `gap`, and a bare number changes nothing.
  const gap = useTransform(glass, at, ["0px", "10px"]);
  const label = useTransform(glass, at, [0, LABEL_W]);
  const words = useTransform(glass, [PILL_H + (CARD_H - PILL_H) * 0.6, CARD_H], [0, 1]);
  return (
    <motion.div className="h-red" style={{ right, bottom, width, height, borderRadius, gap }} aria-hidden>
      <motion.i style={{ width: dot, height: dot, borderRadius: dotRadius, boxShadow: ring }} />
      <motion.span style={{ maxWidth: label, opacity: words }}>Record</motion.span>
    </motion.div>
  );
}
