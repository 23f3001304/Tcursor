import { useEffect, useState } from "react";
import { IconPlus } from "@tabler/icons-react";
import { MAX_KNOBS, MAX_PARTS } from "../../../../shared/made/made";
import type { Made, MadeChange } from "../../../../shared/made/types";
import { Btn, Disclosure } from "../../../controls/Controls";
import { Help } from "./Help";
import { KnobCard } from "./KnobCard";
import { addKnob, isAt, newPart } from "./model/body";
import { FLASH, FORMULAS } from "./model/keys";
import { useDraft } from "./model/useDraft";
import { FormulaField } from "./parts/FormulaField";
import { PartCard } from "./PartCard";

const plus = <IconPlus size={15} />;

export function Formulas({
  made,
  free,
  send,
}: {
  made: Made;
  free: boolean;
  send: (change: MadeChange) => Promise<unknown>;
}) {
  const draft = useDraft(made, send);
  const { body, wrong, edit } = draft;
  const [open, setOpen] = useState<string | null>(body.parts.length === 1 ? "part-0" : null);
  const flip = (id: string) => () => setOpen(open === id ? null : id);
  // What is wrong has to be seen, also when it is in another part than the one that was written.
  useEffect(() => {
    if (typeof wrong?.at.part === "number") setOpen(`part-${wrong.at.part}`);
  }, [wrong]);
  const at = Number(/^part-(\d)$/.exec(open ?? "")?.[1] ?? 0);
  const addPart = (sheets: boolean) => {
    setOpen(`part-${body.parts.length}`);
    edit({ ...body, parts: [...body.parts, newPart(sheets)] }, { part: body.parts.length, key: "" }, true);
  };
  return (
    <Disclosure id={FORMULAS} label="Formulas" note={wrong ? "Not right yet" : undefined}>
      <h3>Parts</h3>
      {body.parts.map((_, i) => (
        <PartCard
          key={`${body.parts.length}-${i}`}
          at={i}
          place={{ on: made.on, free }}
          draft={draft}
          open={open === `part-${i}`}
          onOpen={flip(`part-${i}`)}
        />
      ))}
      {body.parts.length < MAX_PARTS && (
        <div className="e-pair">
          <Btn
            kind="soft"
            icon={plus}
            title="Works on every point of the picture"
            onClick={() => addPart(false)}
          >
            Every point
          </Btn>
          <Btn
            kind="soft"
            icon={plus}
            title="Sheets that bend and fly in space"
            onClick={() => addPart(true)}
          >
            Sheets
          </Btn>
        </div>
      )}
      {(!!body.flash || isAt(wrong, "flash", "flash")) && (
        <FormulaField
          of={FLASH}
          value={body.flash ?? ""}
          why={isAt(wrong, "flash", "flash") ? wrong!.why : ""}
          onEdit={(flash) => edit({ ...body, flash }, { part: "flash", key: "flash" })}
          onDrop={() => edit({ ...body, flash: "" }, { part: "flash", key: "flash" }, true)}
        />
      )}
      <h3>Sliders</h3>
      {body.knobs.map((_, i) => (
        <KnobCard key={i} at={i} draft={draft} open={open === `knob-${i}`} onOpen={flip(`knob-${i}`)} />
      ))}
      {body.knobs.length < MAX_KNOBS && (
        <Btn
          kind="soft"
          icon={plus}
          onClick={() => {
            setOpen(`knob-${body.knobs.length}`);
            edit(addKnob(body), { part: "knob", key: "" }, true);
          }}
        >
          Add a slider
        </Btn>
      )}
      <Help part={body.parts[at] ?? body.parts[0]} word={!!made.word} />
    </Disclosure>
  );
}
