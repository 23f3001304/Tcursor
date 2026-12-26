import { memo } from "react";
import { HUE_OF, SHAPES, type Hue, type Mark } from "./shapes";

export type { Mark } from "./shapes";

const HUES: Hue[] = ["ink", "green", "amber", "pink", "cyan", "blue", "teal"];

export const Glyph = memo(function Glyph({ of, size }: { of: Mark; size: number }) {
  const paint = `url(#e-g-${HUE_OF[of]})`;
  return (
    <svg
      className="e-glyph"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill={paint}
      stroke={paint}
      strokeWidth="0"
      aria-hidden
    >
      {SHAPES[of]}
    </svg>
  );
});

export const GlyphDefs = () => (
  <svg width="0" height="0" style={{ position: "absolute" }} aria-hidden>
    <defs>
      {HUES.map((h) => (
        <linearGradient key={h} id={`e-g-${h}`} gradientUnits="userSpaceOnUse" x1="0" y1="3" x2="0" y2="21">
          <stop style={{ stopColor: `var(--e-g-${h}-1)` }} />
          <stop offset="1" style={{ stopColor: `var(--e-g-${h}-2)` }} />
        </linearGradient>
      ))}
      <linearGradient id="e-slab-edge" x1="0" y1="0" x2="0" y2="1">
        <stop style={{ stopColor: "var(--e-slab-edge-1)" }} />
        <stop offset=".25" style={{ stopColor: "var(--e-slab-edge-2)" }} />
        <stop offset="1" style={{ stopColor: "var(--e-slab-edge-2)" }} />
      </linearGradient>
      <linearGradient id="e-slab-fill" x1="0" y1="0" x2="0" y2="1">
        <stop style={{ stopColor: "var(--e-slab-1)" }} />
        <stop offset="1" style={{ stopColor: "var(--e-slab-2)" }} />
      </linearGradient>
    </defs>
  </svg>
);
