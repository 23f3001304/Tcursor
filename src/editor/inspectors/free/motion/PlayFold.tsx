import { useState } from "react";
import { IconPlus, IconX } from "@tabler/icons-react";
import type { Play } from "../../../../shared/words/types";
import { MAX_PLAYS, PLAY } from "../../../../shared/words/words";
import { Segmented, SwitchRow } from "../../../controls/Controls";
import { playSlots } from "../formula/formulas";
import { AROUNDS, BYS, whoOf, whoOptions } from "../model/options";
import { Pick } from "../parts/Choice";
import { OwnFormula } from "../formula/OwnFormula";
import type { FreeProps } from "../parts/props";

export function PlayFold(p: FreeProps) {
  const { w, send } = p;
  const [picked, setPicked] = useState(0);
  const at = Math.min(picked, Math.max(0, w.play.length - 1));
  const play = w.play[at] ?? PLAY;
  const all = w.play.length ? w.play : [PLAY];
  const patch = (change: Partial<Play>) =>
    send({ play: all.map((q, i) => (i === at ? { ...q, ...change } : q)) });
  const who = whoOptions(play.who);
  const sets = w.play.length > 0 && (
    <div className="e-ons" role="group" aria-label="Sets of formulas">
      {w.play.map((_, i) => (
        <div key={i} className={i === at ? "on" : undefined}>
          <button type="button" aria-pressed={i === at} onClick={() => setPicked(i)}>
            Set {i + 1}
          </button>
          <button
            type="button"
            aria-label={`Remove set ${i + 1}`}
            title="Remove"
            className="off"
            onClick={() => void send({ play: w.play.filter((_q, k) => k !== i) })}
          >
            <IconX size={13} stroke={2} />
          </button>
        </div>
      ))}
      {w.play.length < MAX_PLAYS && (
        <button
          type="button"
          className="add"
          aria-label="Add a set"
          title="Another set of formulas on top, for example for the accent only"
          onClick={() => {
            setPicked(w.play.length);
            void send({ play: [...w.play, PLAY] });
          }}
        >
          <IconPlus size={14} stroke={2.2} />
        </button>
      )}
    </div>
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
