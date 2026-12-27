import { useEffect, useRef, useState, type ReactNode } from "react";
import { FUNCTIONS } from "../../../../shared/words/kinds/formula";
import type { WordsChange } from "../../../../shared/words/types";
import { MAX_FORMULA } from "../../../../shared/words/words";
import { freeTextTry } from "../../../../shared/ipc";
import { Disclosure } from "../../../controls/Controls";
import { debounce } from "../../../util/debounce";
import { whyNot, type Slot } from "./formulas";
import { formulaNote } from "../model/notes";
import type { FreeProps } from "../parts/props";
import { Pick } from "../parts/Choice";

const TYPING_MS = 220;

function Field({ slot, w, words, send }: FreeProps & { slot: Slot }) {
  const now = slot.now(w);
  const [draft, setDraft] = useState<string | null>(null);
  const [why, setWhy] = useState("");
  const turn = useRef(0);
  const latest = useRef({ slot, w, words, send });
  latest.current = { slot, w, words, send };
  const [check] = useState(() =>
    debounce(async (text: string) => {
      const mine = ++turn.current;
      const { slot: s, w: all, words: on, send: keep } = latest.current;
      const change: WordsChange = s.put(all, text);
      try {
        await freeTextTry(on, change);
        if (mine !== turn.current) return;
        setWhy("");
        await keep(change);
      } catch (e) {
        if (mine === turn.current) setWhy(whyNot(e));
      }
    }, TYPING_MS),
  );
  useEffect(() => () => check.flush(), [check]);
  useEffect(() => setDraft((d) => (d === now ? null : d)), [now]);
  return (
    <>
      <textarea
        className={why ? "e-input e-formula wrong" : "e-input e-formula"}
        aria-label={`Formula: ${slot.label}`}
        aria-invalid={!!why || undefined}
        rows={3}
        maxLength={MAX_FORMULA}
        spellCheck={false}
        placeholder="Not used"
        value={draft ?? now}
        onChange={(e) => {
          setDraft(e.target.value);
          check(e.target.value);
        }}
        onKeyDown={(e) => e.stopPropagation()}
        onBlur={() => check.flush()}
      />
      {why ? (
        <p className="e-err" role="alert">
          {why}
        </p>
      ) : (
        <p>{slot.says}</p>
      )}
      <dl className="e-names">
        {slot.names.map(([name, is]) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{is}</dd>
          </div>
        ))}
      </dl>
      <div className="e-functions" aria-label="Functions">
        {FUNCTIONS.map((f) => (
          <span key={f}>{f}</span>
        ))}
      </div>
    </>
  );
}

export function OwnFormula({
  id,
  label = "Own formula",
  note,
  slots,
  extra,
  ...p
}: FreeProps & {
  id: string;
  label?: string;
  note?: string;
  slots: readonly Slot[];
  extra?: (slot: Slot) => ReactNode;
}) {
  const [key, setKey] = useState(() => (slots.find((s) => s.now(p.w)) ?? slots[0]).key);
  const slot = slots.find((s) => s.key === key) ?? slots[0];
  const options = slots.map((s) => ({
    value: s.key,
    label: s.label,
    title: s.says,
    badge: s.now(p.w).trim() ? "In use" : undefined,
  }));
  return (
    <Disclosure id={id} label={label} note={note ?? formulaNote(p.w, slots)}>
      <Pick label="For" value={slot.key} options={options} onChange={setKey} />
      {extra?.(slot)}
      <Field key={slot.key} slot={slot} {...p} />
    </Disclosure>
  );
}
