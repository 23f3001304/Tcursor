import { Disclosure } from "../../../../controls/Controls";
import { LiveColour } from "../../../look/fields/LiveColour";
import { behindNote } from "../../model/notes";
import { PLATES } from "../../model/options";
import { Pick } from "../../parts/Choice";
import { Share } from "../../parts/Share";
import type { FreeProps } from "../../parts/props";

const DARK = "#0e1a2f";

export const BehindFold = ({ w, send, covered }: FreeProps & { covered: boolean }) => {
  const { back, behind } = w;
  return (
    <Disclosure id="free-behind" label="Plate" note={behindNote(w)}>
      <Pick label="Shape" value={back.kind} options={PLATES} onChange={(kind) => send({ back: { kind } })} />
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
      {!covered && (
        <Share
          label="Picture steps back"
          value={behind.back}
          onChange={(v) => send({ behind: { back: v } })}
        />
      )}
    </Disclosure>
  );
};
