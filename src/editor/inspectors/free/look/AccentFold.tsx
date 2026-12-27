import { TEXTURES } from "../../../../shared/words/recipes";
import { MAX_TONES } from "../../../../shared/words/words";
import { Disclosure, Slider } from "../../../controls/Controls";
import { accentNote } from "../model/notes";
import { FONTS, type Option } from "../model/options";
import { Choice, Pick } from "../parts/Choice";
import { Share } from "../parts/Share";
import type { FreeProps } from "../parts/props";
import { isCut, MOST_SLANT, NARROWEST, WIDEST } from "../words/LettersFold";
import { Tones } from "./Tones";

const SAME = "same";
const LETTERS: Option<string>[] = [{ value: SAME, label: "As the rest" }, ...FONTS];
const STUFFS: Option<string>[] = [
  { value: SAME, label: "As the rest" },
  ...TEXTURES.map((t) => ({ value: t.key, label: t.name, title: t.say })),
];
const FILLS: Option<string>[] = [
  { value: SAME, label: "Same" },
  { value: "full", label: "Full" },
  { value: "hollow", label: "Hollow" },
];

export const AccentFold = ({ w, send }: FreeProps) => {
  const { accent, face } = w;
  const fill = accent.hollow === null ? SAME : accent.hollow ? "hollow" : "full";
  return (
    <Disclosure id="free-accent" label="Accent" note={accentNote(w)}>
      <p>How the words in *stars* differ.</p>
      <Tones
        label="Colours"
        tones={accent.tones}
        most={MAX_TONES}
        none="As the rest"
        first="#ffb340"
        onChange={(tones) => send({ accent: { tones } })}
      />
      <Pick
        label="Letters"
        value={accent.font ?? SAME}
        options={LETTERS}
        onChange={(v) => send({ accent: { font: v === SAME ? null : v } })}
      />
      <Pick
        label="Texture"
        value={accent.stuff?.look || SAME}
        options={STUFFS}
        onChange={(v) => send({ accent: { stuff: v === SAME ? null : { look: v } } })}
      />
      <Slider
        min={1}
        max={1000}
        step={1}
        value={accent.weight ?? face.weight}
        onChange={(weight) => void send({ accent: { weight } })}
        label="Weight"
      />
      <Slider
        min={NARROWEST}
        max={WIDEST}
        step={1}
        value={accent.width ?? face.width}
        onChange={(width) => void send({ accent: { width } })}
        disabled={!isCut(accent.font ?? face.font)}
        label="Width"
        formatValue={(v) => `${Math.round(v)}%`}
      />
      <Slider
        min={0}
        max={MOST_SLANT}
        step={0.5}
        value={accent.slant ?? face.slant}
        onChange={(slant) => void send({ accent: { slant } })}
        disabled={!isCut(accent.font ?? face.font)}
        label="Slant"
        formatValue={(v) => `${v}°`}
      />
      <Share
        label="Size"
        value={accent.size}
        min={0.3}
        max={3}
        onChange={(size) => send({ accent: { size } })}
      />
      <Choice
        label="Fill"
        value={fill}
        options={FILLS}
        onChange={(v) => send({ accent: { hollow: v === SAME ? null : v === "hollow" } })}
      />
    </Disclosure>
  );
};
