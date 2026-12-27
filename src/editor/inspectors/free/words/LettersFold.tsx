import { Disclosure, Slider, SwitchRow } from "../../../controls/Controls";
import { inUse } from "../model/notes";
import { Share } from "../parts/Share";
import type { FreeProps } from "../parts/props";

export const MOST_SLANT = 10;
export const NARROWEST = 25;
export const WIDEST = 151;
// Only these letters can be cut to measure, the others come as they are.
export const isCut = (font: string): boolean => font === "rounded";

export function LettersFold({ w, send }: FreeProps) {
  const { face, spot } = w;
  const cut = isCut(face.font);
  const note = inUse([
    face.slant > 0 && cut && "Slant",
    face.round > 0 && cut && "Round",
    face.fill && "Fills the width",
    face.block && "Even lines",
    face.steady && "Steady",
  ]);
  return (
    <Disclosure id="free-letters" label="Letters and lines" note={note}>
      <Slider
        min={0}
        max={MOST_SLANT}
        step={0.5}
        value={face.slant}
        onChange={(slant) => void send({ face: { slant } })}
        disabled={!cut}
        label="Slant"
        formatValue={(v) => `${v}°`}
      />
      <Share
        label="Round ends"
        value={face.round}
        disabled={!cut}
        onChange={(round) => send({ face: { round } })}
      />
      <Share
        label="Between letters"
        value={1 + face.space}
        min={0.85}
        max={2}
        onChange={(v) => send({ face: { space: Math.round((v - 1) * 100) / 100 } })}
      />
      <Share
        label="Between lines"
        value={face.leap}
        min={0.6}
        max={2}
        onChange={(leap) => send({ face: { leap } })}
      />
      <Share
        label="Widest"
        value={spot.wide}
        min={0.1}
        max={1}
        onChange={(wide) => send({ spot: { wide } })}
      />
      <SwitchRow
        label="Fill that width"
        hint="The size follows the words"
        on={face.fill}
        onChange={(fill) => void send({ face: { fill } })}
      />
      <SwitchRow
        label="Lines of one length"
        hint="Short lines get wider letters"
        on={face.block}
        disabled={!cut}
        onChange={(block) => void send({ face: { block } })}
      />
      <SwitchRow
        label="Keep lines steady"
        hint="Others make room as one grows"
        on={face.steady}
        disabled={!cut}
        onChange={(steady) => void send({ face: { steady } })}
      />
    </Disclosure>
  );
}
