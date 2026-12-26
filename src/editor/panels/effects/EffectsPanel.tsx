import type { MouseEvent } from "react";
import type { EditDoc } from "../../../shared/edit";
import { Item, SwitchRow } from "../../controls/Controls";
import type { ShellProps } from "../../shell/shellProps";
import { Art } from "../../timeline/add/Art";
import { Pulled } from "../../timeline/add/Pulled";
import { useCarry } from "../../timeline/add/useCarry";
import { PIECES, THINGS, type Thing } from "../../timeline/model/things";
import { Named, TimeArt } from "./EffectArt";
import { LookFields } from "./LookFields";

export function EffectsPanel({ p, picture }: { p: ShellProps; picture: string }) {
  const { settings } = p.doc;
  const save = (patch: Partial<EditDoc["settings"]>) => p.saveDocSettings({ ...settings, ...patch });
  const made = (thing: Thing, ids: readonly string[]) => {
    if (ids.length && thing.kind === "text") p.focusWords();
  };
  const carry = useCarry(p.line.current, (thing, spot) => {
    void p.edits.place(thing, spot).then((ids) => made(thing, ids));
  });
  const add = async (thing: Thing) => made(thing, await p.edits.add(thing));
  const once = (run: () => void) => (e: MouseEvent) => {
    if (e.detail < 2) run();
  };
  return (
    <>
      <Item>
        <p>Click to add, or drag onto the timeline.</p>
        <div className="e-cards e-gallery" role="group" aria-label="Effects">
          {THINGS.map((t) => (
            <button
              key={t.id}
              type="button"
              title={t.hint}
              onClick={once(() => void add(t))}
              {...carry.bind(t)}
            >
              <Named art={<Art of={t.id} />} name={t.name} />
            </button>
          ))}
        </div>
      </Item>
      <Item>
        <h3>Time</h3>
        <div className="e-cards e-gallery" role="group" aria-label="Time">
          {PIECES.map((t) => {
            const kind = t.id as "speed" | "cut";
            return (
              <button
                key={kind}
                type="button"
                title={t.hint}
                onClick={once(() => void p.edits.piece(kind))}
                {...carry.bind(t)}
              >
                <Named art={<TimeArt of={kind} />} name={t.name} />
              </button>
            );
          })}
          <button
            type="button"
            title="Take out every quiet part"
            onClick={once(() => void p.auto.cutQuiet())}
          >
            <Named art={<TimeArt of="quiet" />} name="Cut silence" />
          </button>
        </div>
      </Item>
      <Item>
        <h3>Whole video</h3>
        <SwitchRow
          label="Spotlight all the time"
          hint="Follows the cursor from start to end"
          on={settings.clickfx.spotlight}
          onChange={(spotlight) => save({ clickfx: { ...settings.clickfx, spotlight } })}
        />
      </Item>
      <LookFields grade={settings.grade} picture={picture} onChange={(grade) => save({ grade })} />
      <Pulled
        carry={carry}
        art={(t) => (t.id === "speed" || t.id === "cut" ? <TimeArt of={t.id} /> : <Art of={t.id} />)}
      />
    </>
  );
}
