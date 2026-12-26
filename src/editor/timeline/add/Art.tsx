import type { ThingId } from "../model/things";

const WORDS: Partial<Record<ThingId, string>> = { title: "Aa", stat: "42%", callout: "Look" };

export const Art = ({ of }: { of: ThingId }) => (
  <span className={`e-art a-${of}`} aria-hidden>
    <i />
    <i />
    <b>{WORDS[of] ?? ""}</b>
  </span>
);
