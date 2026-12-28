import { isChanged } from "../../../shared/looks/look";
import type { Look, LookChange } from "../../../shared/looks/types";
import { looksBack, usesPlace, usesStills } from "../../../shared/made/made";
import type { MadeChange } from "../../../shared/made/types";
import { Btn, Disclosure, Item, SwitchRow } from "../../controls/Controls";
import { useAppSettings } from "../../hooks/doc/useAppSettings";
import type { Stills } from "../../panels/effects/gallery/stills";
import type { LookPageProps } from "../look/LookInspector";
import { CoverNote } from "../look/fields/CoverNote";
import { Moments } from "../look/fields/Moments";
import { Describe, type Asker } from "../parts/Describe";
import { Background } from "../parts/behind/Background";
import { paintsGround } from "../parts/behind/ground";
import { Times } from "../parts/Times";
import { Area } from "./fields/Area";
import { hasKnobs, Knobs } from "./fields/Knobs";
import { comes, Movement, steps } from "./fields/Movement";
import { OwnWord } from "./fields/OwnWord";
import { Formulas } from "./formulas/Formulas";
import { madeChange } from "./model/moved";
import { KeepEffect } from "./ready/KeepEffect";
import { StartFrom } from "./ready/StartFrom";
import "./made.css";

export interface MadePageProps extends LookPageProps {
  picked: readonly Look[];
  plan: Asker;
  pics: Stills;
}

const knobsOf = (k: Look) => JSON.stringify(k.made?.knobs ?? []);

export function MadeInspector(p: MadePageProps) {
  const { look, ids, picked, onApply, edits } = p;
  const { app, write } = useAppSettings();
  const own = { all: app?.own_effects ?? [], write };
  const made = look.made;
  if (!made) return null;
  const one = ids.length === 1;
  const cut = made.on === "cut";
  const alike = picked.every((k) => knobsOf(k) === knobsOf(look));
  const send = (change: LookChange) => onApply({ op: "update_look", id: look.id, ...change });
  const upd = (change: LookChange) => void send(change);
  const sendMade = (change: MadeChange) => send(madeChange(look, change));
  return (
    <>
      <Item>
        {made.say && <p>{made.say}</p>}
        {one && (
          <Describe plan={p.plan} label="Describe a change of this effect" placeholder="Describe a change" />
        )}
      </Item>
      {one && <CoverNote look={look} looks={p.looks} onFront={() => void edits.front(look.id)} />}
      {one && made.word && (
        <Item>
          <OwnWord word={made.word} send={sendMade} />
        </Item>
      )}
      {hasKnobs(look, alike) && (
        <Item>
          <Knobs look={look} made={made} alike={alike} send={send} />
        </Item>
      )}
      {alike && paintsGround(look) && (
        <Item>
          <Background look={look} send={send} />
        </Item>
      )}
      {one && !cut && usesPlace(made) && (
        <Item>
          <Area rect={look.rect} mid={p.mid} upd={upd} />
        </Item>
      )}
      {one && usesStills(made) && (
        <Item>
          <Moments
            stills={look.stills ?? []}
            thumbs={p.thumbs}
            dur={p.dur}
            now={p.now}
            onSeek={p.onSeek}
            onChange={(stills) => upd({ stills })}
          />
        </Item>
      )}
      {(comes(made) || steps(made) || looksBack(made)) && (
        <Item>
          <Movement made={made} send={sendMade} />
        </Item>
      )}
      {one && !cut && (
        <Item>
          <SwitchRow
            label="Whole video"
            hint={look.whole ? "On from start to end" : undefined}
            on={look.whole}
            onChange={(on) => void edits.setWhole(look.id, on)}
          />
          <Times
            s={look.start_ms}
            e={look.end_ms}
            room={look.whole ? null : p.room}
            onStart={(start_ms) => upd({ start_ms })}
            onEnd={(end_ms) => upd({ end_ms })}
          />
        </Item>
      )}
      <Item>
        <Disclosure id="made-start" label="Start from another">
          <StartFrom look={look} own={own.all} pics={p.pics} onPick={(t) => void edits.swapMade(ids, t)} />
        </Disclosure>
        {one && <Formulas made={made} free={false} send={sendMade} />}
      </Item>
      <Item>
        {one && <KeepEffect look={look} own={own} />}
        <div className="e-pair">
          <Btn kind="soft" disabled={one && !isChanged(look)} onClick={() => void edits.reset(ids)}>
            Reset
          </Btn>
          <Btn kind="soft" onClick={p.onRemove}>
            Remove
          </Btn>
        </div>
      </Item>
    </>
  );
}
