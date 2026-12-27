import type { ThingId } from "../model/things";

const WORDS: Partial<Record<ThingId, string>> = { text: "Aa" };

export const Art = ({ of }: { of: ThingId }) => (
  <span className={`e-art a-${of}`} aria-hidden>
    <i />
    <i />
    <b>{WORDS[of] ?? ""}</b>
  </span>
);
