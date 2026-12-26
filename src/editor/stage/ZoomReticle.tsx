import { motion } from "motion/react";

const SPRING = { type: "spring", stiffness: 420, damping: 34, mass: 0.6 } as const;

export function ZoomReticle({
  x,
  y,
  aiming,
  dragging,
  onPointerDown,
}: {
  x: number;
  y: number;
  aiming: boolean;
  dragging: boolean;
  onPointerDown?: (e: React.PointerEvent) => void;
}) {
  return (
    <motion.div
      className={`e-aim${aiming ? " on" : ""}${dragging ? " drag" : ""}`}
      initial={false}
      animate={{ left: `${x * 100}%`, top: `${y * 100}%` }}
      transition={dragging ? { duration: 0 } : SPRING}
      title={aiming ? "Drag to aim this zoom" : undefined}
      onPointerDown={onPointerDown}
    >
      <svg viewBox="-22 -22 44 44" width={44} height={44} aria-hidden>
        {["ink", undefined].map((c) => (
          <g key={c ?? "line"} className={c}>
            <circle r={13} />
            <path d="M0-19V-8M0 19V8M-19 0H-8M19 0H8" />
          </g>
        ))}
        <circle className="dot" r={2.5} />
      </svg>
    </motion.div>
  );
}
