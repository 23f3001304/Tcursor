import { useState } from "react";
import { IconPlus } from "@tabler/icons-react";
import { MOTION_GROUPS, MOTIONS } from "../../../../shared/words/recipes";
import type { WordsChange } from "../../../../shared/words/types";
import { MAX_WAVES } from "../../../../shared/words/words";
import { Btn, Item } from "../../../controls/Controls";
import type { Stills } from "../../../panels/effects/gallery/stills";
import { addStep, addWave, canAdd, partsOf, type Part } from "../model/motion/steps";
import { STRENGTHS, strengthOf, withStrength } from "../model/motion/strength";
import { MarksFold } from "../motion/marks/MarksFold";
import { PlayFold } from "../motion/PlayFold";
import { StepCard } from "../motion/StepCard";
import { WaveCard } from "../motion/WaveCard";
import { ReadyShelf } from "../parts/ReadyShelf";
import { Share } from "../parts/Share";
import type { FreeProps } from "../parts/props";
import { SavedTexts, SaveText, type Saved } from "../saved/SavedTexts";
import { hasMotion } from "../saved/textLooks";

const STILL = "none";
const NOTHING: WordsChange = {
  motion: null,
  show: null,
  from: null,
  steps: null,
  waves: null,
  play: null,
  marks: null,
  warp: null,
  air: null,
  finish: null,
  trail: null,
  echo: null,
};
const GROUP_OF = new Map(
  MOTIONS.map((m) => [m.key, MOTION_GROUPS.find((g) => g.key === m.group)?.name ?? ""]),
);
const NONE = {
  value: STILL,
  label: "Still",
  title: "There from start to end, without a movement",
  group: MOTION_GROUPS[0].name,
  art: <strong>Aa</strong>,
};
const plus = <IconPlus size={15} />;

export function MotionTab({
  one,
  len,
  now,
  pics,
  saved,
  ...p
}: FreeProps & { one: boolean; len: number; now: () => number; pics: Stills; saved: Saved }) {
  const { w, send } = p;
  const [open, setOpen] = useState<string | null>(null);
  const parts = partsOf(w);
  const strength = strengthOf(w);
  const still = !w.steps.length && !w.waves.length && !w.play.length;
  const flip = (id: string) => () => setOpen(open === id ? null : id);
  const add = (part: Part) => {
    const change = addStep(w, part, now());
    if (!change) return;
    setOpen(`step-${w.steps.length}`);
    void send(change);
  };
  const cards = (part: Part) =>
    parts[part].map((it) => (
      <StepCard
        key={it.at}
        {...p}
        it={it}
        part={part}
        len={len}
        open={open === `step-${it.at}`}
        onOpen={flip(`step-${it.at}`)}
      />
    ));
  const more = (part: Part, label: string) => (
    <Btn kind="soft" icon={plus} disabled={!canAdd(w)} onClick={() => add(part)}>
      {label}
    </Btn>
  );
  return (
    <>
      <Item>
        <SavedTexts saved={saved} has={hasMotion} onUse={(words) => void send(words)} />
        <ReadyShelf
          kind="motion"
          label="Motion"
          many="motions"
          value={still ? STILL : w.motion || null}
          ready={MOTIONS}
          groupOf={(key) => GROUP_OF.get(key) ?? ""}
          none={NONE}
          pics={pics}
          onChange={(motion) => void send(motion === STILL ? NOTHING : { motion })}
        />
        <SaveText w={w} first="motion" saved={saved} />
      </Item>
      {strength !== null && (
        <Item>
          <Share
            label="How strong"
            value={strength}
            min={STRENGTHS[0]}
            max={STRENGTHS[1]}
            onChange={(v) => send(withStrength(w, v))}
          />
        </Item>
      )}
      {one && (
        <>
          <Item>
            <h3>Comes in</h3>
            {cards("come")}
            {!parts.come.length && <p>It is there from the start.</p>}
            {more("come", "Add a step")}
          </Item>
          <Item>
            <h3>Stays</h3>
            {cards("stay")}
            {w.waves.map((_, i) => (
              <WaveCard
                key={`wave-${i}`}
                {...p}
                at={i}
                open={open === `wave-${i}`}
                onOpen={flip(`wave-${i}`)}
              />
            ))}
            {more("stay", "Add a step at the playhead")}
            <Btn
              kind="soft"
              icon={plus}
              disabled={w.waves.length >= MAX_WAVES}
              onClick={() => {
                const change = addWave(w);
                if (!change) return;
                setOpen(`wave-${w.waves.length}`);
                void send(change);
              }}
            >
              Add a loop
            </Btn>
          </Item>
          <Item>
            <h3>Leaves</h3>
            {cards("leave")}
            {!parts.leave.length && <p>It is gone when its time is over.</p>}
            {more("leave", "Add a step")}
          </Item>
          <Item>
            <MarksFold {...p} />
            <PlayFold {...p} />
          </Item>
        </>
      )}
    </>
  );
}
