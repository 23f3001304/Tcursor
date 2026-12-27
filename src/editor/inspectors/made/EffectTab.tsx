import type { Look, LookChange } from "../../../shared/looks/types";
import type { MadeChange } from "../../../shared/made/types";
import { Btn, Disclosure, Item } from "../../controls/Controls";
import type { LookEdits } from "../../hooks/edits/makeLooks";
import type { Stills } from "../../panels/effects/gallery/stills";
import { EffectName } from "./fields/EffectName";
import { hasKnobs, Knobs } from "./fields/Knobs";
import { comes, Movement, steps } from "./fields/Movement";
import { Formulas } from "./formulas/Formulas";
import { madeChange } from "./model/moved";
import { KeepEffect, type OwnEffects } from "./ready/KeepEffect";
import { StartFrom } from "./ready/StartFrom";
import "./made.css";

// The effect that lies on a text: something else than its look and its movement, which work without one.
export function EffectTab({
  look,
  one,
  own,
  pics,
  ids,
  edits,
  send,
}: {
  look: Look;
  one: boolean;
  own: OwnEffects;
  pics: Stills;
  ids: readonly string[];
  edits: Pick<LookEdits, "swapMade">;
  send: (change: LookChange) => Promise<unknown>;
}) {
  const { made } = look;
  const shelf = (
    <StartFrom look={look} own={own.all} pics={pics} onPick={(t) => void edits.swapMade(ids, t)} />
  );
  if (!made)
    return (
      <Item>
        <p>An effect works on the whole text at once: it cuts, melts or prints the letters.</p>
        {shelf}
      </Item>
    );
  const sendMade = (change: MadeChange) => send(madeChange(look, change));
  return (
    <>
      <Item>
        <div className="e-effect-on">
          <EffectName name={made.name} onName={(name) => sendMade({ name })} />
          <Btn kind="soft" onClick={() => void send({ made: null })}>
            Take it off
          </Btn>
        </div>
        {made.say && <p>{made.say}</p>}
      </Item>
      {hasKnobs(look, one) && (
        <Item>
          <Knobs look={look} made={made} alike={one} send={send} />
        </Item>
      )}
      {(comes(made) || steps(made)) && (
        <Item>
          <Movement made={made} send={sendMade} />
        </Item>
      )}
      <Item>
        <Disclosure id="made-start" label="Start from another">
          {shelf}
        </Disclosure>
        {one && <Formulas made={made} free send={sendMade} />}
        {one && <KeepEffect look={look} own={own} />}
      </Item>
    </>
  );
}
