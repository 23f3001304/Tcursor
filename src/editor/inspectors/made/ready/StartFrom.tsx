import type { OwnEffect } from "../../../../hud/settings/settings";
import type { Look } from "../../../../shared/looks/types";
import { READY_GROUPS, readyFor } from "../../../../shared/made/recipes";
import { Shelf } from "../../../controls/Controls";
import type { Stills } from "../../../panels/effects/gallery/stills";
import { ThingArt } from "../../../panels/effects/gallery/ThingArt";
import { keptThing, readyThing } from "../../../timeline/model/lookThings";
import type { Thing } from "../../../timeline/model/things";

const FEW = 6;

export function StartFrom({
  look,
  own,
  pics,
  onPick,
}: {
  look: Look;
  own: readonly OwnEffect[];
  pics: Stills;
  onPick: (t: Thing) => void;
}) {
  const ready = readyFor(look);
  const place = readyThing(ready[0]).look;
  const other = new Set(ready.map((r) => readyThing(r).look));
  const mine = own.map(keptThing).filter((t) => t.look === place || other.has(t.look));
  const all = [...mine, ...ready.map(readyThing)];
  const many = READY_GROUPS.filter((g) => ready.some((r) => r.group === g.key));
  return (
    <Shelf
      label="Start from another"
      many={many.length === 1 ? many[0].name.toLowerCase() : "effects"}
      options={all.map((t) => ({
        value: t.made!.id,
        label: t.name,
        title: t.made!.say,
        group: t.made!.kept ? "Yours" : t.hint,
        art: <ThingArt of={t} pics={pics} />,
      }))}
      value={look.made?.like ?? null}
      count={FEW}
      onChange={(id) => onPick(all.find((t) => t.made!.id === id)!)}
    />
  );
}
