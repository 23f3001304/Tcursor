import type { Asset } from "../../../../shared/ipc/graphics";
import { ASSET_KIND } from "../../../timeline/model/graphicThings";

const many = (n: number, word: string): string => `${n} ${word}${n === 1 ? "" : "s"}`;

// What it is, and what there is in it to work with.
export function aboutAsset(a: Asset): string {
  const [parts, moves] = [a.parts?.length ?? 0, a.moves?.length ?? 0];
  const has = [
    a.kind === "moving" && a.fps > 0 && `${(a.frames / a.fps).toFixed(1)} s`,
    a.kind !== "picture" && a.kind !== "moving" && parts > 0 && many(parts, "part"),
    moves > 0 && many(moves, "movement"),
  ].filter(Boolean);
  return [ASSET_KIND[a.kind] ?? "Asset", ...has].join(", ");
}
