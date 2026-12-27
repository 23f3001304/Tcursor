import { useState } from "react";
import { IconDots } from "@tabler/icons-react";
import type { OwnEffect, Settings } from "../../../../hud/settings/settings";
import { Btn, Item } from "../../../controls/Controls";
import { below, useMenu } from "../../../menu/MenuHost";
import type { ShellProps } from "../../../shell/shellProps";
import type { Carry } from "../../../timeline/add/useCarry";
import { keptThing } from "../../../timeline/model/lookThings";
import type { Thing } from "../../../timeline/model/things";
import { LookName } from "../../layout/LookName";
import { nameError } from "../../layout/named";
import type { Stills } from "../gallery/stills";
import { ThingArt } from "../gallery/ThingArt";
import { MakeOwn } from "./MakeOwn";
import { removeOwn, renameOwn } from "./ownEffects";

export function YoursPage({
  p,
  own,
  write,
  pics,
  carry,
  onAdd,
}: {
  p: ShellProps;
  own: readonly OwnEffect[];
  write: (change: (s: Settings) => Settings) => void;
  pics: Stills;
  carry: Carry;
  onAdd: (t: Thing) => void;
}) {
  const menu = useMenu();
  const [naming, setNaming] = useState<string | null>(null);
  const more = (el: Element, o: OwnEffect) =>
    menu.open(below(el), {
      title: o.name,
      hint: "",
      items: [
        { label: "Rename", run: () => setNaming(o.id) },
        { label: "Delete", bad: true, run: () => write((s) => removeOwn(s, o.id)) },
      ],
    });
  const row = (o: OwnEffect) => {
    const t = keptThing(o);
    return (
      <div className="e-saved e-saved-pic" key={o.id}>
        <button
          type="button"
          title={t.made!.say}
          onClick={(e) => e.detail < 2 && onAdd(t)}
          {...carry.bind(t)}
        >
          <span className="e-card-art">
            <ThingArt of={t} pics={pics} />
          </span>
          <span>{o.name}</span>
        </button>
        <Btn
          label={`More for ${o.name}`}
          icon={<IconDots size={16} />}
          onClick={(e) => more(e.currentTarget, o)}
        />
      </div>
    );
  };
  return (
    <>
      <MakeOwn p={p} />
      <Item>
        <h3>Kept effects</h3>
        {!own.length && <p>Keep an effect on its page, and it is here for every video.</p>}
        {own.map((o) =>
          naming === o.id ? (
            <LookName
              key={o.id}
              what="effect"
              initial={o.name}
              check={(n) => nameError(n, own, o.id)}
              onCancel={() => setNaming(null)}
              onCommit={(n) => {
                write((s) => renameOwn(s, o.id, n));
                setNaming(null);
              }}
            />
          ) : (
            row(o)
          ),
        )}
      </Item>
    </>
  );
}
