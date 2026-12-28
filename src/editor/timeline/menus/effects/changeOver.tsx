import { IconLayoutGrid, IconTransitionRight } from "@tabler/icons-react";
import { groupName, LOOKS } from "../../../../shared/looks/catalog";
import { titleOf } from "../../../../shared/looks/look";
import { lookOf } from "../../../../shared/made/made";
import { tidy, type MenuRow } from "../../../menu/types";
import type { ShellProps } from "../../../shell/shellProps";
import { cutAt, joinNear, joinsOf } from "../../model/joins";
import { READY_THINGS } from "../../model/lookThings";
import type { Thing } from "../../model/things";
import { icon } from "../parts";

const CUTS = LOOKS.filter((e) => e.place === "cut" && e.group !== "own");
const READY = READY_THINGS.filter((t) => t.look === lookOf("cut"));
const FEW_READY = [
  "dive",
  "from-the-click",
  "grid-switch",
  "swiss-tiles",
  "strips",
  "block-push",
  "through-the-word",
];
const FEW = ["slide", "whip", "page-turn"];

// The few and the one that is there are in sight, all the others answer to their name when it is typed.
export function changeOver(p: ShellProps, t: number, near?: number): MenuRow | null {
  const join = joinNear(joinsOf(p.doc, p.dur), t, near);
  if (!join) return null;
  const now = cutAt(p.doc.looks, join.at);
  const set = (key: string) => {
    if (!now) return void p.edits.looks.add(key, { at: join.at });
    p.picks.pick([now.id]);
    void p.edits.looks.swap([now.id], key);
  };
  const setReady = (thing: Thing) => {
    if (!now) return void p.edits.looks.addMade(thing, join.at);
    p.picks.pick([now.id]);
    void p.edits.looks.swapMade([now.id], thing);
  };
  const ready = READY.map((t) => ({
    few: FEW_READY.includes(t.made!.id),
    row: { label: t.name, more: t.hint, on: t.made!.id === now?.made?.like, run: () => setReady(t) },
  }));
  const plain = CUTS.map((e) => ({
    few: FEW.includes(e.key),
    row: { label: e.name, more: groupName(e.group), on: e.key === now?.look, run: () => set(e.key) },
  }));
  type Offer = { few: boolean; row: MenuRow };
  const seen = (all: Offer[]) =>
    all.filter((o) => o.few || o.row.on).map((o) => ({ ...o.row, more: undefined }));
  return {
    label: "Change over with…",
    icon: icon(IconTransitionRight),
    more: now && titleOf(now),
    sub: tidy([
      { label: "Nothing", on: !now, run: () => now && void p.edits.remove([now.id]) },
      ...seen(ready),
      "-",
      ...seen(plain),
      "-",
      {
        label: "All change-overs…",
        icon: icon(IconLayoutGrid),
        run: () => {
          p.onSeek(join.at);
          p.picks.openSection("effects");
        },
      },
    ]),
    rest: [...ready, ...plain].filter((o) => !o.few && !o.row.on).map((o) => o.row),
  };
}
