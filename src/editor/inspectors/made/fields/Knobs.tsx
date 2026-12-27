import type { Look, LookChange } from "../../../../shared/looks/types";
import { hasStrength, FIRST_STRENGTH } from "../../../../shared/looks/look";
import { knobNow, MAX_TONES, usesTones } from "../../../../shared/made/made";
import type { Knob, Made } from "../../../../shared/made/types";
import { Slider } from "../../../controls/Controls";
import { Tones } from "../../free/look/Tones";
import { pct } from "../../parts/item";
import { dialOf } from "../model/dial";

type Send = (change: LookChange) => Promise<unknown>;

function KnobSlider({ k, look, send }: { k: Knob; look: Look; send: Send }) {
  const dial = dialOf(k);
  const usual = dial.shown(k.at);
  return (
    <Slider
      min={dial.min}
      max={dial.max}
      step={dial.step}
      value={dial.shown(knobNow(k, look.set))}
      usual={usual}
      onChange={(v) => void send({ set: { [k.key]: v === usual ? null : dial.kept(v) } })}
      label={k.name}
      formatValue={dial.text}
    />
  );
}

export const hasKnobs = (look: Look, alike: boolean): boolean =>
  hasStrength(look) || (alike && !!look.made && (!!look.made.knobs?.length || usesTones(look.made)));

// `alike`: whether everything that is picked has these sliders.
export function Knobs({ look, made, alike, send }: { look: Look; made: Made; alike: boolean; send: Send }) {
  return (
    <>
      {alike && made.knobs?.map((k) => <KnobSlider key={k.key} k={k} look={look} send={send} />)}
      {hasStrength(look) && (
        <Slider
          min={0}
          max={100}
          step={1}
          value={Math.round(look.strength * 100)}
          usual={FIRST_STRENGTH * 100}
          onChange={(v) => void send({ strength: v / 100 })}
          label="Strength"
          formatValue={pct}
        />
      )}
      {alike && usesTones(made) && (
        <Tones
          label="Colours"
          tones={made.tones ?? []}
          most={MAX_TONES}
          none="Usual"
          onChange={(tones) => send({ made: { tones } })}
        />
      )}
    </>
  );
}
