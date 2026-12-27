import type { LookGroup } from "../../../shared/looks/catalog";
import { GROUP_SHAPES } from "../../shell/glyphs/groupShapes";
import type { Block } from "../model/blocks";
import type { Paint } from "./pen";

export const MARK_W = 20;
const SIZE = 14;
const paths = new Map<string, [soft: Path2D, solid: Path2D]>();

function pathsOf(group: LookGroup): [Path2D, Path2D] {
  let got = paths.get(group);
  if (!got) {
    const { soft, solid } = GROUP_SHAPES[group];
    paths.set(group, (got = [new Path2D(soft), new Path2D(solid)]));
  }
  return got;
}

export function drawMark({ pen }: Paint, mark: Block["mark"], x: number, mid: number): number {
  if (!mark || !(mark in GROUP_SHAPES)) return 0;
  const [soft, solid] = pathsOf(mark as LookGroup);
  pen.save();
  pen.translate(x, mid - SIZE / 2);
  pen.scale(SIZE / 24, SIZE / 24);
  const alpha = pen.globalAlpha;
  pen.globalAlpha = alpha * 0.45;
  pen.fill(soft);
  pen.globalAlpha = alpha;
  pen.fill(solid, "evenodd");
  pen.restore();
  return MARK_W;
}
