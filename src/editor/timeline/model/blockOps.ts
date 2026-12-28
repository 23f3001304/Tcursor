import type { EditDoc, EditOp } from "../../../shared/edit";
import type { SelectedClip } from "../../model/selected";
import { selectedClip } from "../../model/selected";
import { TRIM_IN, TRIM_OUT, type Block } from "./blocks";

export const oneOp = (ops: EditOp[]): EditOp | null =>
  ops.length > 1 ? { op: "batch", ops } : (ops[0] ?? null);

export interface Change {
  from: Block;
  to: Block;
}

function spanOp({ from, to }: Change): EditOp | null {
  const start_ms = Math.round(to.s);
  const end_ms = Math.round(to.e);
  const { id } = to;
  const span = { id, start_ms, end_ms };
  const layered = to.row === from.row ? span : { ...span, layer: to.row };
  switch (to.kind) {
    case "zoom":
      return { op: "update_zoom", ...layered };
    case "fx":
      return { op: "update_effect", ...layered };
    case "look":
      return { op: "update_look", ...layered };
    case "text":
      return { op: "update_text", ...layered };
    case "sound":
    case "voice":
      return { op: "update_sound", ...layered };
    case "music":
      return { op: "update_sound", ...layered, whole: false };
    case "caption":
      return { op: "update_caption", ...span };
    case "layout":
      return { op: "update_layout_seg", ...span };
    case "cut":
      return { op: "update_cut", ...span };
    case "speed":
      return { op: "update_speed", ...span };
    case "cam":
      return { op: "update_camera_move", id, t_ms: start_ms };
    case "clip":
      return { op: "update_clip", id, src_in_ms: start_ms, src_out_ms: end_ms };
    case "trim":
      return null;
  }
}

const same = ({ from, to }: Change) =>
  Math.round(from.s) === Math.round(to.s) && Math.round(from.e) === Math.round(to.e) && from.row === to.row;

export function opsForChanges(changes: Change[], blocks: readonly Block[], dur: number): EditOp[] {
  const real = changes.filter((c) => !same(c));
  const ops = real.flatMap((c) => spanOp(c) ?? []);
  if (!real.some((c) => c.to.kind === "trim")) return ops;
  const at = (id: string) => real.find((c) => c.to.id === id)?.to ?? blocks.find((b) => b.id === id);
  const inMs = Math.round(at(TRIM_IN)?.e ?? 0);
  const outMs = Math.round(at(TRIM_OUT)?.s ?? dur);
  return [...ops, { op: "set_trim", in_ms: inMs, out_ms: outMs >= dur ? 0 : outMs }];
}

export function removeOp(hit: SelectedClip): EditOp {
  switch (hit.kind) {
    case "zoom":
      return { op: "remove_zoom", id: hit.zoom.id };
    case "fx":
    case "mask":
      return { op: "remove_effect", id: hit.effect.id };
    case "look":
      return { op: "remove_look", id: hit.look.id };
    case "layout":
      return { op: "remove_layout_seg", id: hit.layout.id };
    case "cam":
      return { op: "remove_camera_move", id: hit.move.id };
    case "cut":
      return { op: "remove_cut", id: hit.cut.id };
    case "speed":
      return { op: "remove_speed", id: hit.speed.id };
    case "caption":
      return { op: "remove_caption", id: hit.caption.id };
    case "text":
      return { op: "remove_text", id: hit.text.id };
    case "sound":
    case "voice":
    case "music":
      return { op: "remove_sound", id: hit.sound.id };
    case "clip":
      return { op: "remove_clip", id: hit.clip.id };
  }
}

export const removeOps = (doc: EditDoc, ids: readonly string[]): EditOp | null =>
  oneOp(ids.flatMap((id) => selectedClip(doc, id) ?? []).map(removeOp));
