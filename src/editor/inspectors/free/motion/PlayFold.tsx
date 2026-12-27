import { useState } from "react";
import type { Play } from "../../../../shared/words/types";
import { MAX_PLAYS, PLAY } from "../../../../shared/words/words";
import { Segmented, SwitchRow } from "../../../controls/Controls";
import { playSlots } from "../formula/formulas";
import { AROUNDS, BYS, whoOf, whoOptions } from "../model/options";
import { Pick } from "../parts/Choice";
import { OwnFormula } from "../formula/OwnFormula";
import type { FreeProps } from "../parts/props";
import { Sets } from "./card/Sets";

export function PlayFold(p: FreeProps) {
  const { w, send } = p;
  const [picked, setPicked] = useState(0);
  const at = Math.min(picked, Math.max(0, w.play.length - 1));
  const play = w.play[at] ?? PLAY;
  const all = w.play.length ? w.play : [PLAY];
  const patch = (change: Partial<Play>) =>
    send({ play: all.map((q, i) => (i === at ? { ...q, ...change } : q)) });
  const who = whoOptions(play.who);
  const sets = (
    <Sets
      label="Sets of formulas"
      names={w.play.map((_, i) => `Set ${i + 1}`)}
      at={at}
      most={MAX_PLAYS}
      more="Another set of formulas on top, for example for the accent only"
      onPick={setPicked}
      onDrop={(i) => send({ play: w.play.filter((_q, k) => k !== i) })}
      onAdd={() => {
        setPicked(w.play.length);
        return send({ play: [...w.play, PLAY] });
      }}
    />
  );
  return (
    <OwnFormula
      key={at}
      id="free-play"
      slots={playSlots(at)}
      extra={() => (
        <>
          {sets}
          <Segmented
            value={play.by}
            options={BYS}
            onChange={(by) => void patch({ by })}
            ariaLabel="Moves by"
          />
          <Pick
            label="Who"
            value={who.value}
            options={who.options}
            onChange={(v) => patch({ who: whoOf(v, play.who) })}
          />
          <Pick
            label="Around"
            value={play.around}
            options={AROUNDS}
            onChange={(around) => patch({ around })}
          />
          <SwitchRow label="Cut off at its line" on={play.slot} onChange={(slot) => void patch({ slot })} />
        </>
      )}
      {...p}
    />
  );
}
