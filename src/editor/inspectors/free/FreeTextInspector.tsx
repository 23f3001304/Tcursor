import { useState } from "react";
import type { Look, LookChange } from "../../../shared/looks/types";
import type { WordsChange } from "../../../shared/words/types";
import { MAX_CHARS, whole } from "../../../shared/words/words";
import { Btn, Item, Segmented, SwitchRow } from "../../controls/Controls";
import type { Plan } from "../../director/plan/usePlan";
import { useAppSettings } from "../../hooks/doc/useAppSettings";
import type { LookEdits } from "../../hooks/edits/makeLooks";
import type { Stills } from "../../panels/effects/gallery/stills";
import { EffectTab } from "../made/EffectTab";
import type { ItemProps } from "../parts/item";
import { Times } from "../parts/Times";
import { Describe } from "../parts/Describe";
import { Words } from "../text/fields/Words";
import type { FreeProps } from "./parts/props";
import { LookTab } from "./tabs/LookTab";
import { MotionTab } from "./tabs/MotionTab";
import { WordsTab } from "./tabs/WordsTab";
import "./free.css";

export type Tab = "words" | "look" | "motion" | "effect";
const TABS: { value: Tab; label: string }[] = [
  { value: "words", label: "Words" },
  { value: "look", label: "Look" },
  { value: "motion", label: "Motion" },
  { value: "effect", label: "Effect" },
];
let last: Tab = "words";

export interface FreePageProps extends ItemProps {
  look: Look;
  edits: LookEdits;
  plan: Pick<Plan, "phase" | "ask" | "stop">;
  pics: Stills;
  now: () => number;
  onRemove: () => void;
}

export function FreeTextInspector(p: FreePageProps) {
  const { look, ids, room, onApply, edits } = p;
  const [tab, setTab] = useState(last);
  const { app, write } = useAppSettings();
  const one = ids.length === 1;
  const words = look.words ?? { text: "" };
  const change = (c: LookChange) => onApply({ op: "update_look", id: look.id, ...c });
  const send = (c: WordsChange) => change({ words: c });
  const free: FreeProps = { w: whole(words), words, send };
  const saved = { all: app?.text_looks ?? [], write };
  const go = (to: Tab) => {
    last = to;
    setTab(to);
  };
  const time = one && (
    <>
      <SwitchRow
        label="Whole video"
        hint={look.whole ? "On from start to end" : undefined}
        on={look.whole}
        onChange={(on) => void edits.setWhole(look.id, on)}
      />
      <Times
        s={look.start_ms}
        e={look.end_ms}
        room={look.whole ? null : room}
        onStart={(start_ms) => void onApply({ op: "update_look", id: look.id, start_ms })}
        onEnd={(end_ms) => void onApply({ op: "update_look", id: look.id, end_ms })}
      />
    </>
  );
  return (
    <>
      <Item>
        <Describe
          plan={p.plan}
          label="Describe a change of this text"
          placeholder="Describe it: melt like ice"
        />
        {one && (
          <>
            <Words
              name="Words"
              rows={2}
              max={MAX_CHARS}
              value={words.text}
              onChange={(text) => send({ text })}
            />
            <p className="e-stars">
              Put <b>*stars*</b> around the words that stand out.
            </p>
          </>
        )}
        <Segmented value={tab} options={TABS} onChange={go} ariaLabel="Part of the text" />
      </Item>
      {tab === "words" && <WordsTab {...free} time={time} />}
      {tab === "look" && <LookTab {...free} look={look} change={change} pics={p.pics} saved={saved} />}
      {tab === "motion" && (
        <MotionTab
          {...free}
          one={one}
          len={Math.max(0.05, (look.end_ms - look.start_ms) / 1000)}
          now={() => Math.max(0, (p.now() - look.start_ms) / 1000)}
          pics={p.pics}
          saved={saved}
        />
      )}
      {tab === "effect" && (
        <EffectTab
          look={look}
          one={one}
          own={{ all: app?.own_effects ?? [], write }}
          pics={p.pics}
          ids={ids}
          edits={edits}
          send={change}
        />
      )}
      <Item>
        <Btn kind="soft" onClick={p.onRemove}>
          Remove
        </Btn>
      </Item>
    </>
  );
}
