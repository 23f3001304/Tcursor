import type { EditDoc, EditOp } from "../../../shared/edit";
import { dressed } from "../../model/graphic";
import { selectedClip, wordFor, type SelectedClip } from "../../model/selected";
import { oneOp, opsForChanges, removeOps, type Change } from "../../timeline/model/blockOps";
import { blocksOf, type Block, type Span } from "../../timeline/model/blocks";
import { pieceAt } from "../../timeline/model/pieces";
import { addOp, spotFor, startFor, type Spot, type Thing } from "../../timeline/model/things";
import type { PickedFrom } from "../input/usePicks";
import { copiesOf, newIds } from "./copies";
import { makeLooks } from "./makeLooks";
import { splitThing, SPLITS } from "./split";

export interface EditIo {
  apply: (op: EditOp) => Promise<EditDoc | null>;
  doc: () => EditDoc | null;
  time: () => number;
  dur: () => number;
  picks: () => readonly string[];
  pick: (ids: readonly string[], from?: PickedFrom) => void;
  say: (text: string) => void;
  show: (span: Span) => void;
  look: (ms: number) => void;
  view: (ms: number) => { cx: number; cy: number; scale: number };
}
export interface AddMore {
  after?: (id: string) => EditOp[];
  from?: PickedFrom;
}

const SPLIT_ROOM = 300;
export const inside = (b: Span, t: number): boolean => t > b.s + SPLIT_ROOM && t < b.e - SPLIT_ROOM;

export function makeEdits(io: EditIo) {
  let turn: Promise<unknown> = Promise.resolve();
  const inTurn = <T>(job: () => Promise<T>): Promise<T> => {
    const mine = turn.then(job);
    turn = mine.catch(() => {});
    return mine;
  };
  const run = async (op: EditOp | null): Promise<EditDoc | null> => (op ? io.apply(op) : null);
  const blocks = (): Block[] => {
    const doc = io.doc();
    return doc ? blocksOf(doc, io.dur()) : [];
  };
  const hits = (ids: readonly string[]): SelectedClip[] => {
    const doc = io.doc();
    return doc ? ids.flatMap((id) => selectedClip(doc, id) ?? []) : [];
  };

  async function addRun(op: EditOp, more: AddMore = {}): Promise<string[]> {
    const before = io.doc();
    const after = before && (await run(op));
    if (!before || !after) return [];
    const all = newIds(before, after);
    const ids = op.op === "set_speed" ? all.slice(0, 1) : all;
    const next = more.after && ids.length ? oneOp(more.after(ids[0])) : null;
    if (next) await run(next);
    if (ids.length) io.pick(ids, more.from);
    const made = blocks().find((b) => b.id === ids[0]);
    if (made) io.show(made);
    return ids;
  }

  const lookAt = (id: string): void => {
    const b = blocks().find((q) => q.id === id);
    if (!b) return;
    const [from, to] = [b.s + b.rampIn, b.e - b.rampOut];
    if (to > from && (io.time() < from || io.time() > to)) io.look(from);
  };

  const place = async (t: Thing, spot: Spot, more?: AddMore): Promise<string[]> => {
    if (t.kind === "music") return placeMusic(t, spot, more);
    const row = t.kind === "zoom" && spot.row > 0 ? spot.row : null;
    const after = (id: string) => [
      ...(row === null ? [] : [{ op: "update_zoom", id, layer: row } as EditOp]),
      ...(more?.after?.(id) ?? []),
    ];
    const ids = await addRun(addOp(looks.boxed(dressed(t), spot.s), spot), { ...more, after });
    if (t.id === "mix") await looks.boxes(ids);
    if (ids.length) lookAt(ids[0]);
    return ids;
  };
  const placeMusic = async (t: Thing, spot: Spot, more?: AddMore): Promise<string[]> => {
    const there = blocks().find((b) => b.kind === "music" && b.s < spot.e && b.e > spot.s);
    const op = addOp(t, spot);
    if (!there) return addRun({ ...op, whole: spot.s <= 0 && spot.e >= io.dur() } as EditOp, more);
    await run({ op: "update_sound", id: there.id, music: { style: t.sound!.style } });
    io.pick([there.id], more?.from);
    return [there.id];
  };
  const looks = makeLooks({ io, blocks, run, inTurn, place });

  return {
    run,
    blocks,
    addRun,
    place,
    looks,
    add: (t: Thing, at = startFor(t, io.time()), more?: AddMore): Promise<string[]> => {
      if (t.id === "mix") return looks.mix(t.look!, at);
      if (t.made || t.art) return looks.addMade(t, at);
      if (t.kind === "look") return looks.add(t.look!, { at, rect: t.rect, like: t.like });
      return inTurn(async () => {
        const spot = spotFor(t, blocks(), io.dur(), at);
        if (spot) return place(t, spot, more);
        io.say(`There is no room for another ${t.name.toLowerCase()}`);
        return [];
      });
    },
    piece: (kind: "cut" | "speed", at = io.time(), factor = 2): Promise<void> =>
      inTurn(async () => {
        const spot = pieceAt(kind, blocks(), at, io.dur());
        if (typeof spot === "string") return io.pick([spot]);
        if (!spot)
          return io.say(`There is no room here for another ${kind === "cut" ? "cut" : "speed change"}`);
        const span = { start_ms: spot.s, end_ms: spot.e };
        await addRun(kind === "cut" ? { op: "add_cut", ...span } : { op: "set_speed", ...span, factor });
      }),
    remove: async (ids: readonly string[] = io.picks()): Promise<void> => {
      const doc = io.doc();
      const op = doc && removeOps(doc, ids);
      if (!op) return;
      io.pick([]);
      await run(op);
    },
    duplicate: (ids: readonly string[] = io.picks()): Promise<void> =>
      inTurn(async () => {
        const items = copiesOf(blocks(), ids, io.dur());
        if (items.length) await addRun({ op: "duplicate", items });
        else if (ids.length) io.say("There is no room for a copy");
      }),
    split: async (t: number = io.time()): Promise<void> => {
      const picked = blocks().filter((b) => io.picks().includes(b.id) && b.kind !== "clip");
      if (!picked.length) return void (await addRun({ op: "split_at", at_ms: Math.round(t) }));
      for (const b of picked) if (inside(b, t)) await splitThing(b, Math.round(t), run);
    },
    canSplit: (t: number = io.time()): boolean => {
      const picked = blocks().filter((b) => io.picks().includes(b.id) && b.kind !== "clip");
      return picked.length
        ? picked.some((b) => SPLITS.has(b.kind) && inside(b, t))
        : inside({ s: 0, e: io.dur() }, t);
    },
    change: async (changes: Change[]): Promise<readonly Block[] | null> => {
      const all = blocks();
      const op = oneOp(opsForChanges(changes, all, io.dur()));
      if (!op) return all;
      const doc = await run(op);
      return doc && blocksOf(doc, io.dur());
    },
    order: async (id: string, over: string): Promise<void> => {
      const to_index = io.doc()?.clips.findIndex((c) => c.id === over) ?? -1;
      if (to_index >= 0) await run({ op: "move_clip", id, to_index });
    },
    selectAll: (): void => {
      const first = hits(io.picks())[0];
      const word = first && wordFor(first);
      const doc = io.doc();
      const ids = blocks().filter((b) => {
        const h = b.kind === "trim" || !doc ? null : selectedClip(doc, b.id);
        return h && h.kind !== "clip" && (!first || (h.kind === first.kind && wordFor(h) === word));
      });
      io.pick(ids.map((b) => b.id));
    },
  };
}

export type Edits = ReturnType<typeof makeEdits>;
