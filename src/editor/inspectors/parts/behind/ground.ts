import type { Look, LookChange } from "../../../../shared/looks/types";
import { hasGround, knobNow } from "../../../../shared/made/made";
import { madeChange } from "../../made/model/moved";

const KNOB = "ground";
const DARK = "#0e1a2f";

export interface Ground {
  // The colour that comes back when somebody wants a ground again.
  tone: string;
  much: number;
  paint: (tone: string) => LookChange;
  set: (much: number) => LookChange;
}

export const groundKnob = ({ made }: Look) => made?.knobs?.find((k) => k.key === KNOB);
// Whether the first colour of an effect is the one behind everything else.
export const paintsGround = (k: Look): boolean => !!groundKnob(k) || (!!k.made && hasGround(k.made));

// The flat colour behind words has three homes: the effect on them can have a slider for it or lay one under
// its sheets, and without an effect the text has its own.
export function groundOf(k: Look): Ground | null {
  const { made } = k;
  if (made && paintsGround(k)) {
    const knob = groundKnob(k);
    const [first = DARK, ...rest] = made.tones ?? [];
    const set = (much: number): LookChange =>
      knob ? { set: { [KNOB]: much } } : { made: { ground: much === 1 ? null : much } };
    const much = knob ? knobNow(knob, k.set) : (made.ground ?? 1);
    const paint = (tone: string): LookChange => {
      const tones = madeChange(k, { tones: [tone, ...rest] });
      if (much > 0) return tones;
      return knob ? { ...tones, ...set(1) } : { made: { tones: [tone, ...rest], ground: null } };
    };
    return { tone: first, much, set, paint };
  }
  if (!k.words) return null;
  const { tone = null, much = 1 } = k.words.behind ?? {};
  return {
    tone: tone ?? DARK,
    much: tone ? much : 0,
    set: (v) => ({ words: { behind: { much: v } } }),
    paint: (v) => ({ words: { behind: { tone: v, ...(much <= 0 && { much: 1 }) } } }),
  };
}
