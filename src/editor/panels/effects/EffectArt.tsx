import type { ReactNode } from "react";

export type TimeThing = "speed" | "cut" | "quiet";
const WORDS: Record<TimeThing, string> = { speed: "2×", cut: "", quiet: "" };

export const TimeArt = ({ of }: { of: TimeThing }) => (
  <span className={`e-art a-${of}`} aria-hidden>
    <b>{WORDS[of]}</b>
  </span>
);

export const Named = ({ art, name }: { art: ReactNode; name: string }) => (
  <>
    <span className="e-card-art">{art}</span>
    <span className="e-card-name">{name}</span>
  </>
);
