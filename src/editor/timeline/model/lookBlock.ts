import type { Look } from "../../../shared/edit";
import { entryOf } from "../../../shared/looks/catalog";
import { coverOf, titleOf } from "../../../shared/looks/look";
import { firstWords, isFree, textRamps } from "../../model/freeText";
import { lookMark } from "../../model/selected";
import type { Block } from "./blocks";

// The playhead goes to a moment inside these when a look is added: a cut shows best in its middle.
export function lookRamp(key: string, len: number): number {
  const cut = entryOf(key)?.place === "cut";
  return Math.round(cut ? len * 0.45 : Math.min(900, len * 0.3));
}

export function lookBlock(k: Look, all: readonly Look[]): Partial<Block> {
  const cover = coverOf(k, all);
  const ramp = lookRamp(k.look, k.end_ms - k.start_ms);
  const [rampIn, rampOut] = isFree(k) ? textRamps(k) : [ramp, ramp];
  return {
    row: k.layer,
    label: firstWords(k.words) || titleOf(k),
    mark: lookMark(k.look),
    hint: cover ? `${cover.full ? "Covered" : "Partly covered"} by ${titleOf(cover.by)}` : "",
    covered: cover?.full ?? false,
    rampIn,
    rampOut,
  };
}
