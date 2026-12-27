import type { Look, LookChange } from "../../../../shared/looks/types";
import { hasStrength, FIRST_STRENGTH } from "../../../../shared/looks/look";
import { knobNow, MAX_TONES, usesTones } from "../../../../shared/made/made";
import type { Knob, Made } from "../../../../shared/made/types";
import { Slider } from "../../../controls/Controls";
import { Tones } from "../../free/look/Tones";
import { groundKnob, paintsGround } from "../../parts/behind/ground";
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

// The colour behind everything has a control of its own: here are the others.
const ownTones = (look: Look, made: Made) => {
  const ground = paintsGround(look) ? 1 : 0;
  const all = made.tones ?? [];
  return {
    ground: all.slice(0, ground),
    rest: all.slice(ground),
    shown: usesTones(made) && (!ground || all.length > 1),
  };
};

// `alike`: whether everything that is picked has these sliders.
export function Knobs({ look, made, alike, send }: { look: Look; made: Made; alike: boolean; send: Send }) {
  const { ground, rest, shown } = ownTones(look, made);
  const knobs = made.knobs?.filter((k) => k !== groundKnob(look));
  return (
    <>
      {alike && knobs?.map((k) => <KnobSlider key={k.key} k={k} look={look} send={send} />)}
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
      {alike && shown && (
        <Tones
          label="Colours"
          tones={rest}
          most={MAX_TONES - ground.length}
          none="Usual"
          onChange={(tones) => send({ made: { tones: [...ground, ...tones] } })}
        />
      )}
    </>
  );
}
