import { IconTransitionRight } from "@tabler/icons-react";
import { LOOKS } from "../../../../shared/looks/catalog";
import { titleOf } from "../../../../shared/looks/look";
import { lookOf } from "../../../../shared/made/made";
import type { MenuRow } from "../../../menu/types";
import type { ShellProps } from "../../../shell/shellProps";
import { cutAt, joinNear, joinsOf } from "../../model/joins";
import { READY_THINGS } from "../../model/lookThings";
import type { Thing } from "../../model/things";
import { icon } from "../parts";

const CUTS = LOOKS.filter((e) => e.place === "cut" && e.group !== "own");
const READY = READY_THINGS.filter((t) => t.look === lookOf("cut"));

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
  return {
    label: "Change over with…",
    icon: icon(IconTransitionRight),
    more: now && titleOf(now),
    sub: [
      { label: "Nothing", on: !now, run: () => now && void p.edits.remove([now.id]) },
      ...READY.map((t) => ({ label: t.name, on: t.made!.id === now?.made?.like, run: () => setReady(t) })),
      "-",
      ...CUTS.map((e) => ({ label: e.name, on: e.key === now?.look, run: () => set(e.key) })),
    ],
  };
}
