import { useState } from "react";
import { IconX } from "@tabler/icons-react";
import type { Kind } from "../../../../shared/words/types";
import { Picker } from "../../../controls/Controls";
import { addFinish, dropFinish, finishesOf, kindsLeft, patchFinish } from "../model/finishes";
import { KINDS, labelIn, WHENS } from "../model/options";
import { Pick } from "../parts/Choice";
import { Share } from "../parts/Share";
import type { FreeProps } from "../parts/props";

export function Finishes({ w, send }: FreeProps) {
  const [open, setOpen] = useState<Kind | null>(null);
  const all = finishesOf(w);
  const own = all.find((f) => f.finish.look === open) ?? null;
  const left = kindsLeft(w);
  return (
    <>
      <h3>Finishes</h3>
      {all.length > 0 && (
        <div className="e-ons" role="group" aria-label="Finishes">
          {all.map((f) => {
            const name = labelIn(KINDS, f.finish.look);
            return (
              <div key={`${f.from}-${f.at}`} className={f === own ? "on" : undefined}>
                <button
                  type="button"
                  aria-pressed={f === own}
                  title={`Change ${name.toLowerCase()}`}
                  onClick={() => setOpen(f === own ? null : f.finish.look)}
                >
                  {name}
                </button>
                <button
                  type="button"
                  aria-label={`Remove ${name}`}
                  title="Remove"
                  className="off"
                  onClick={() => void send(dropFinish(w, f))}
                >
                  <IconX size={13} stroke={2} />
                </button>
              </div>
            );
          })}
        </div>
      )}
      {own && (
        <>
          <Share
            label="How much"
            value={own.finish.much}
            onChange={(much) => send(patchFinish(w, own, { much }))}
          />
          <Pick
            label="When"
            value={own.finish.when}
            options={WHENS}
            onChange={(when) => send(patchFinish(w, own, { when }))}
          />
        </>
      )}
      <Picker<string>
        value=""
        options={left}
        ariaLabel="Add a finish"
        label="Add a finish"
        onChange={(key) => {
          const change = addFinish(w, key as Kind);
          if (!change) return;
          setOpen(key as Kind);
          void send(change);
        }}
      />
    </>
  );
}
