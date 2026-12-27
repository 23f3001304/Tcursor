import { Disclosure, Slider, SwitchRow } from "../../../controls/Controls";
import { colourNote } from "../model/notes";
import { OVERS } from "../model/options";
import { Choice } from "../parts/Choice";
import type { FreeProps } from "../parts/props";
import { OneTone } from "./Tones";

const FASTEST = 2;

export const ColourFold = ({ w, send }: FreeProps) => {
  const { ink } = w;
  return (
    <Disclosure id="free-colour" label="Colour details" note={colourNote(w)}>
      <Choice label="Across" value={ink.over} options={OVERS} onChange={(over) => send({ ink: { over } })} />
      <Slider
        min={-180}
        max={180}
        step={5}
        value={ink.angle}
        onChange={(angle) => void send({ ink: { angle } })}
        label="Direction"
        formatValue={(v) => `${Math.round(v)}°`}
      />
      <Slider
        min={-FASTEST}
        max={FASTEST}
        step={0.05}
        value={ink.flow}
        onChange={(flow) => void send({ ink: { flow } })}
        label="Colours travel"
        formatValue={(v) => (v ? `${+v.toFixed(2)} a second` : "No")}
      />
      <OneTone
        label="Outline colour"
        tone={ink.rim_tone}
        first="#0e1a2f"
        onChange={(rim_tone) => send({ ink: { rim_tone } })}
      />
      <OneTone
        label="Glow colour"
        tone={ink.glow_tone}
        onChange={(glow_tone) => send({ ink: { glow_tone } })}
      />
      <OneTone
        label="Depth colour"
        tone={ink.deep_tone}
        first="#0e1a2f"
        onChange={(deep_tone) => send({ ink: { deep_tone } })}
      />
      <SwitchRow
        label="Hollow letters"
        hint="Only their outline"
        on={ink.hollow}
        onChange={(hollow) => void send({ ink: { hollow } })}
      />
    </Disclosure>
  );
};
