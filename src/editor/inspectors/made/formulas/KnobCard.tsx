import { useEffect, useState } from "react";
import { MAX_CHOICES, MAX_NAME } from "../../../../shared/made/made";
import type { Knob } from "../../../../shared/made/types";
import { Card } from "../../free/motion/card/Card";
import { asChoice, isAt, keyError, renameKnob, withKnob, withoutKnob } from "./model/body";
import type { Draft } from "./model/useDraft";
import { NumberInput } from "./parts/NumberInput";

// The short name is only taken over when it is left: the formulas follow it, and half a name could be one
// that they already use for something else.
function Short({ at, draft }: { at: number; draft: Draft }) {
  const { body, wrong, edit } = draft;
  const { key } = body.knobs[at];
  const [typed, setTyped] = useState<string | null>(null);
  useEffect(() => setTyped(null), [key]);
  const said = typed?.trim() ?? key;
  const why = said === key ? "" : keyError(said, body, at);
  const late = isAt(wrong, "knob", key) ? wrong!.why : "";
  return (
    <>
      <label className="e-worded">
        Name in the formulas
        <input
          className={why || late ? "e-input e-formula wrong" : "e-input e-formula"}
          aria-invalid={!!(why || late) || undefined}
          spellCheck={false}
          autoComplete="off"
          value={typed ?? key}
          onChange={(e) => setTyped(e.target.value)}
          onBlur={() => {
            if (said !== key && !why) edit(renameKnob(body, at, said), { part: "knob", key: said }, true);
            setTyped(null);
          }}
          onKeyDown={(e) => {
            e.stopPropagation();
            if (e.key === "Enter") e.currentTarget.blur();
            if (e.key === "Escape") setTyped(null);
          }}
        />
      </label>
      {(why || late) && (
        <p className="e-err" role="alert">
          {why || late}
        </p>
      )}
    </>
  );
}

const wordsIn = (text: string): string[] =>
  text
    .split(",")
    .map((n) => n.trim())
    .filter(Boolean)
    .slice(0, MAX_CHOICES);
function Choices({ names, put }: { names: readonly string[]; put: (names: string[]) => void }) {
  const now = names.join(", ");
  const [typed, setTyped] = useState<string | null>(null);
  useEffect(() => setTyped(null), [now]);
  return (
    <label className="e-worded">
      Choices, with commas between them
      <input
        className="e-input"
        placeholder="None: it is a slider"
        autoComplete="off"
        value={typed ?? now}
        onChange={(e) => setTyped(e.target.value)}
        onBlur={() => {
          if (typed !== null && typed !== now) put(wordsIn(typed));
          setTyped(null);
        }}
        onKeyDown={(e) => {
          e.stopPropagation();
          if (e.key === "Enter") e.currentTarget.blur();
        }}
      />
    </label>
  );
}

export function KnobCard({
  at,
  draft,
  open,
  onOpen,
}: {
  at: number;
  draft: Draft;
  open: boolean;
  onOpen: () => void;
}) {
  const { body, edit } = draft;
  const k = body.knobs[at];
  const put = (change: Partial<Knob>, atOnce = true) =>
    edit(withKnob(body, at, change), { part: "knob", key: k.key }, atOnce);
  return (
    <Card
      name={k.name}
      says={k.names?.length ? `${k.key}, ${k.names.join(", ")}` : `${k.key}, from ${k.from} to ${k.to}`}
      open={open}
      onOpen={onOpen}
      onDrop={() => edit(withoutKnob(body, at), { part: "knob", key: k.key }, true)}
    >
      <label className="e-worded">
        Name
        <input
          className="e-input"
          maxLength={MAX_NAME}
          value={k.name}
          autoComplete="off"
          onChange={(e) => put({ name: e.target.value }, false)}
          onKeyDown={(e) => e.stopPropagation()}
        />
      </label>
      <Short at={at} draft={draft} />
      <Choices names={k.names ?? []} put={(names) => put(asChoice(k, names))} />
      <div className="e-three">
        <NumberInput label="From" value={k.from} onChange={(from) => put({ from })} />
        <NumberInput label="To" value={k.to} onChange={(to) => put({ to })} />
        <NumberInput label="Usual" value={k.at} onChange={(v) => put({ at: v })} />
      </div>
    </Card>
  );
}
