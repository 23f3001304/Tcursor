import type { EditOp } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { OnFields } from "../../inspectors/only/OnFields";
import { CUT, EFFECT, LIGHT, WORDS } from "../../inspectors/only/sides";
import { isFree } from "../../model/freeText";
import { isGraphic } from "../../model/graphic";
import type { Picked } from "../../model/selected";
import type { ShellProps } from "../shellProps";
import { fanOut } from "./fanOut";

// The first thing on the page of every effect: what it is for.
export function OnItem({ p, picked }: { p: ShellProps; picked: Picked }) {
  const { first } = picked;
  if (!picked.same || (first.kind !== "look" && first.kind !== "fx")) return null;
  const ids = p.picks.picks;
  const base = {
    ids,
    doc: p.doc,
    objects: p.objects,
    picking: p.picking,
    hasWebcam: p.hasWebcam,
    onApply: (op: EditOp) => p.applyOp(fanOut(op, ids)),
  };
  if (first.kind === "fx") {
    const { object } = first.effect;
    return <OnFields {...base} only={object ? { object } : undefined} sides={LIGHT} edge={false} />;
  }
  const { look } = first;
  const words = isFree(look) || isGraphic(look);
  const cut = entryOf(look.look)?.place === "cut";
  return <OnFields {...base} only={look.only} sides={words ? WORDS : cut ? CUT : EFFECT} edge />;
}
