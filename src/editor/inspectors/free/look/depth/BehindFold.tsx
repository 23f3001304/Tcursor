import { Disclosure } from "../../../../controls/Controls";
import { LiveColour } from "../../../look/fields/LiveColour";
import { behindNote } from "../../model/notes";
import { PLATES } from "../../model/options";
import { Pick } from "../../parts/Choice";
import { Share } from "../../parts/Share";
import type { FreeProps } from "../../parts/props";
import { OneTone } from "../Tones";

const DARK = "#0e1a2f";

export const BehindFold = ({ w, send }: FreeProps) => {
  const { back, behind } = w;
  return (
    <Disclosure id="free-behind" label="Behind the words" note={behindNote(w)}>
      <Pick label="Plate" value={back.kind} options={PLATES} onChange={(kind) => send({ back: { kind } })} />
      {back.kind !== "none" && (
        <>
          <LiveColour
            label="Colour"
            value={back.tone}
            first={DARK}
            onChange={(tone) => send({ back: { tone } })}
          />
          <Share label="Strength" value={back.alpha} onChange={(alpha) => send({ back: { alpha } })} />
          <Share label="Round corners" value={back.round} onChange={(round) => send({ back: { round } })} />
          <Share label="Room around" value={back.pad} onChange={(pad) => send({ back: { pad } })} />
        </>
      )}
      <OneTone
        label="Flat ground"
        tone={behind.tone}
        first={DARK}
        none="None"
        onChange={(tone) => send({ behind: { tone } })}
      />
      {!behind.tone && (
        <>
          <Share label="Darker picture" value={behind.dark} onChange={(dark) => send({ behind: { dark } })} />
          <Share label="Softer picture" value={behind.soft} onChange={(soft) => send({ behind: { soft } })} />
          <Share label="Step back" value={behind.back} onChange={(v) => send({ behind: { back: v } })} />
        </>
      )}
    </Disclosure>
  );
};
