import type { EditDoc, EditOp } from "../../../shared/edit";
import { oneOp, opsForChanges } from "../../timeline/model/blockOps";
import { LAYERED, type Block, type BlockKind } from "../../timeline/model/blocks";
import { newIds } from "./copies";

export const SPLITS: ReadonlySet<BlockKind> = new Set([
  ...(["zoom", "caption", "layout", "fx", "look", "text", "voice", "music", "speed"] as const),
]);

const resize = (b: Block, s: number, e: number): EditOp | null =>
  oneOp(opsForChanges([{ from: b, to: { ...b, s, e } }], [], b.e));

export async function splitThing(
  b: Block,
  t: number,
  run: (op: EditOp | null) => Promise<EditDoc | null>,
): Promise<void> {
  if (b.kind === "caption") return void (await run({ op: "split_caption", id: b.id, at_ms: t }));
  if (b.kind === "voice") return void (await run({ op: "split_speech", id: b.id, at_ms: t }));
  if (!SPLITS.has(b.kind)) return;
  const early = b.e - t > t - b.s;
  const keep = early ? { s: b.s, e: t } : { s: t, e: b.e };
  const rest = early ? { s: t, e: b.e } : { s: b.s, e: t };
  const cut = await run(resize(b, keep.s, keep.e));
  if (!cut) return;
  const item = { id: b.id, start_ms: rest.s };
  const made = await run({
    op: "duplicate",
    items: [LAYERED.has(b.kind) ? { ...item, layer: b.row } : item],
  });
  const id = made && newIds(cut, made)[0];
  if (!id) return;
  const copy = { ...b, id, s: rest.s, e: rest.s + (keep.e - keep.s) };
  await run(resize(copy, rest.s, rest.e));
}
