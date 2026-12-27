import {
  FIRST_TONES,
  hasOwnTones,
  hexOf,
  MORE_TONES,
  ownTones,
  plainTones,
  styleOf,
  type NamedTone,
} from "../../../../shared/art/read/tones";
import { Btn, Disclosure, fromHex } from "../../../controls/Controls";
import { StyleRow } from "../../../panels/graphics/style/StyleRow";
import { FONTS } from "../../free/model/options";
import { Pick } from "../../free/parts/Choice";
import { LiveColour } from "../../look/fields/LiveColour";
import type { GraphicProps } from "../parts/props";

type Font = (typeof FONTS)[number]["value"];

export function StyleFields({ art, send }: GraphicProps) {
  const style = styleOf(art.style);
  const own = hasOwnTones(art);
  // The main colours come with a few others to pick from, the rest only with the one of the style.
  const tone =
    (few: boolean) =>
    ({ key, label }: NamedTone) => (
      <LiveColour
        key={key}
        label={label}
        value={hexOf(art, key) ?? "#ffffff"}
        first={style.tones[key] ?? "#ffffff"}
        options={few ? undefined : [{ name: "As in the style", rgb: fromHex(style.tones[key] ?? "#ffffff") }]}
        onChange={(hex) => send({ tones: { [key]: hex === style.tones[key] ? null : hex } })}
      />
    );
  return (
    <>
      <Disclosure id="graphic-style" label="Style" note={style.name} start>
        <StyleRow value={style.key} onChange={(key) => void send({ style: key })} />
        <Pick
          label="Letters"
          value={(art.font || style.font) as Font}
          options={FONTS}
          onChange={(font) => send({ font: font === style.font ? null : font })}
        />
      </Disclosure>
      <Disclosure id="graphic-tones" label="Colours" note={own ? "Some of its own" : `From ${style.name}`}>
        {[...FIRST_TONES, ...ownTones(art)].map(tone(true))}
        <h4 className="e-more-tones">Everything else</h4>
        {MORE_TONES.map(tone(false))}
        <Btn kind="soft" disabled={!hasOwnTones(art)} onClick={() => void send(plainTones(art))}>
          Back to the colours of the style
        </Btn>
      </Disclosure>
    </>
  );
}
