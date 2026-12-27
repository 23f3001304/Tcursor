import { useState } from "react";
import type { Mark, Shape } from "../../../../../shared/words/types";
import { MARK, MAX_MARKS, MAX_TONES } from "../../../../../shared/words/words";
import { Disclosure, Picker, Segmented, SwitchRow } from "../../../../controls/Controls";
import { markSlots } from "../../formula/formulas";
import { OwnFormula } from "../../formula/OwnFormula";
import { Tones } from "../../look/Tones";
import { newMark, nameOfMark } from "./marks";
import { inUse } from "../../model/notes";
import { BYS, MARKS, whoOf, whoOptions } from "../../model/options";
import { Pick } from "../../parts/Choice";
import type { FreeProps } from "../../parts/props";
import { Share } from "../../parts/Share";
import { Sets } from "../card/Sets";

const ID = "free-marks";
const NAME = "Shapes with the words";

export function MarksFold(p: FreeProps) {
  const { w, send } = p;
  const [picked, setPicked] = useState(0);
  const at = Math.min(picked, Math.max(0, w.marks.length - 1));
  const mark = w.marks[at] ?? MARK;
  const add = (shape: Shape) => {
    setPicked(w.marks.length);
    return send({ marks: [...w.marks, newMark(shape)] });
  };
  if (!w.marks.length)
    return (
      <Disclosure id={ID} label={NAME} note="">
        <p>A bubble behind a line, a frame, a tick, an arrow. They move with the words.</p>
        <Picker<string>
          value=""
          options={MARKS}
          ariaLabel="Add a shape"
          label="Add a shape"
          onChange={(shape) => void add(shape as Shape)}
        />
      </Disclosure>
    );
  const patch = (change: Partial<Mark>) =>
    send({ marks: w.marks.map((m, i) => (i === at ? { ...m, ...change } : m)) });
  const who = whoOptions(mark.who);
  const names = w.marks.map(nameOfMark);
  return (
    <OwnFormula
      key={at}
      id={ID}
      label={NAME}
      note={inUse(names)}
      slots={markSlots(at)}
      extra={() => (
        <>
          <Sets
            label="Shapes"
            names={names}
            at={at}
            most={MAX_MARKS}
            more="Another shape"
            onPick={setPicked}
            onDrop={(i) => send({ marks: w.marks.filter((_m, k) => k !== i) })}
            onAdd={() => add("box")}
          />
          <Pick
            label="Shape"
            value={mark.shape}
            options={MARKS}
            onChange={(shape) => patch({ ...newMark(shape), by: mark.by, who: mark.who, tones: mark.tones })}
          />
          <Segmented
            value={mark.by}
            options={BYS}
            onChange={(by) => void patch({ by })}
            ariaLabel="One for each"
          />
          <Pick
            label="Who"
            value={who.value}
            options={who.options}
            onChange={(v) => patch({ who: whoOf(v, mark.who) })}
          />
          <Tones
            label="Shape colours"
            tones={mark.tones}
            most={MAX_TONES}
            onChange={(tones) => patch({ tones })}
          />
          <Share label="Shape shadow" value={mark.shadow} onChange={(shadow) => patch({ shadow })} />
          <SwitchRow label="Over the letters" on={mark.front} onChange={(front) => void patch({ front })} />
          <SwitchRow
            label="Letters only inside"
            on={mark.holds}
            onChange={(holds) => void patch({ holds })}
          />
        </>
      )}
      {...p}
    />
  );
}
