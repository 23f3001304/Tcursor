import { IconPencil } from "@tabler/icons-react";
import type { EditDoc, EditOp, Only } from "../../../shared/edit";
import { Btn, Disclosure, Item, Picker, Segmented, Slider } from "../../controls/Controls";
import type { Objects } from "../../hooks/doc/useObjects";
import type { Picking } from "../../hooks/input/usePicking";
import { nextObjectId, objectOf, onOps, sideOf, type Side } from "../../model/objects";
import { oneOp } from "../../timeline/model/blockOps";
import { PickFields } from "./PickFields";
import type { SideOption } from "./sides";
import "./only.css";

const ANOTHER = "+";
const SOFTEST = 120;
const FAR = 60;
const FARTHEST = 400;

export interface OnProps {
  ids: readonly string[];
  doc: EditDoc;
  // What it is for now. A spotlight has only the object.
  only: Only | undefined;
  sides: SideOption[];
  // Whether its edge can be changed, and whether it can stay near the object.
  edge: boolean;
  objects: Objects;
  picking: Picking;
  hasWebcam: boolean;
  onApply: (op: EditOp) => Promise<unknown>;
}

const px = (v: number) => `${v} px`;
const left = (s: number) => (s < 60 ? "less than a minute left" : `about ${Math.ceil(s / 60)} min left`);

function Found({ id, objects }: { id: string; objects: Objects }) {
  const { now, trouble } = objects;
  const why = trouble.find(([own]) => own === id)?.[1];
  if (now?.id === id)
    return (
      <div className="e-busy" role="status">
        <span>
          {now.line || "Looking for it"}, {Math.round(now.part * 100)}%
          {now.left_s != null && `, ${left(now.left_s)}`}
        </span>
        <Btn kind="soft" onClick={objects.stop}>
          Stop
        </Btn>
      </div>
    );
  if (!why) return null;
  return (
    <div className="e-busy" role="alert">
      <span>{why}</span>
      <Btn kind="soft" onClick={() => objects.again(id)}>
        Try again
      </Btn>
    </div>
  );
}

// The row that says what an effect is for: everything, one object, or all but that one.
export function OnFields({ ids, doc, only, sides, edge, objects, picking, hasWebcam, onApply }: OnProps) {
  const all = doc.objects ?? [];
  const { pick } = picking;
  const mine = pick && ids.includes(pick.ids[0]) ? pick : null;
  const side: Side = mine && !mine.id ? (mine.rest ? "rest" : "one") : sideOf(only);
  const now = objectOf(doc, only?.object);
  const send = (object: string | null, rest: boolean) => {
    const op = oneOp(onOps(doc, ids, object, rest));
    if (op) void onApply(op);
  };
  const choose = (to: Side) => {
    if (to === side && ids.length === 1) return;
    if (mine) picking.stop();
    const object = only?.object ?? all[all.length - 1]?.id;
    if (to === "all") return only && send(null, false);
    if (object) send(object, to === "rest");
    else picking.begin(ids, to === "rest");
  };
  const set = (change: Partial<Only>) => {
    if (only) void onApply({ op: "update_look", id: ids[0], only: { ...only, ...change } });
  };
  const byName = all.map((o) => ({ value: o.id, label: o.name }));
  return (
    <Item>
      <h3>{sides[0].value === "all" && sides[0].label === "In front" ? "Stands" : "On"}</h3>
      <Segmented value={side} options={sides} onChange={choose} ariaLabel="On" />
      {mine && (
        <PickFields
          pick={mine}
          picking={picking}
          hasWebcam={hasWebcam}
          name={`Object ${nextObjectId(all).slice(1)}`}
        />
      )}
      {!mine && only && now && (
        <>
          <div className="e-object">
            <Picker
              value={now.id}
              options={[...byName, { value: ANOTHER, label: "Another one" }]}
              onChange={(id) =>
                id === ANOTHER ? picking.begin(ids, !!only.rest) : id !== now.id && send(id, !!only.rest)
              }
              ariaLabel="The object"
            />
            <Btn
              kind="soft"
              label="Change its shape"
              icon={<IconPencil size={16} stroke={1.8} />}
              onClick={() => picking.begin(ids, !!only.rest, now.id)}
            />
          </div>
          <Found id={now.id} objects={objects} />
          {edge && (
            <Disclosure id="only-edge" label="Its edge">
              <Slider
                min={0}
                max={Math.max(SOFTEST, only.soft ?? 0)}
                step={1}
                value={Math.round(only.soft ?? 0)}
                usual={0}
                onChange={(soft) => set({ soft })}
                label="Soft"
                formatValue={px}
              />
              <Slider
                min={Math.min(-FAR, only.grow ?? 0)}
                max={Math.max(FAR, only.grow ?? 0)}
                step={1}
                value={Math.round(only.grow ?? 0)}
                usual={0}
                onChange={(grow) => set({ grow })}
                label="Wider"
                formatValue={px}
              />
              {only.rest && (
                <Slider
                  min={0}
                  max={Math.max(FARTHEST, only.reach ?? 0)}
                  step={5}
                  value={Math.round(only.reach ?? 0)}
                  usual={0}
                  onChange={(reach) => set({ reach })}
                  label="Only near it"
                  formatValue={(v) => (v ? px(v) : "Off")}
                />
              )}
            </Disclosure>
          )}
        </>
      )}
    </Item>
  );
}
