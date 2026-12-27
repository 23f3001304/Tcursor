import type { EditDoc, EditOp, Look, Rect4 } from "../../../shared/edit";
import { entryOf, mixOf } from "../../../shared/looks/catalog";
import { naturalMs, wholeOf } from "../../../shared/looks/look";
import { FIRST_TEXT, textOf } from "../../../shared/words/recipes";
import { FREE_TEXT } from "../../../shared/words/words";
import { oneOp } from "../../timeline/model/blockOps";
import type { Block } from "../../timeline/model/blocks";
import { joinNear, joinsOf } from "../../timeline/model/joins";
import { boxAround, lookThing, mixThing, textThing } from "../../timeline/model/lookThings";
import { MIN_LEN, rowFor } from "../../timeline/model/place";
import { probeFor, type Spot, type Thing } from "../../timeline/model/things";
import { isGraphic } from "../../model/graphic";
import { resetOps, swapGraphicOps, swapMadeOps } from "./lookOps";
import type { AddMore, EditIo } from "./makeEdits";

export interface LookBase {
  io: EditIo;
  blocks: () => Block[];
  run: (op: EditOp | null) => Promise<EditDoc | null>;
  inTurn: <T>(job: () => Promise<T>) => Promise<T>;
  place: (t: Thing, spot: Spot, more?: AddMore) => Promise<string[]>;
}

const needsBox = (key: string): boolean => !!entryOf(key)?.needs.includes("rect");

export function makeLooks({ io, blocks, run, inTurn, place }: LookBase) {
  const all = (): Look[] => io.doc()?.looks ?? [];
  const boxAt = (ms: number): Rect4 => {
    const { cx, cy, scale } = io.view(ms);
    return boxAround([cx, cy], 1 / Math.max(1, scale));
  };

  const spotAt = (t: Thing, want: number, cut: boolean): Spot => {
    const doc = io.doc();
    const dur = io.dur();
    const join = cut && doc ? joinNear(joinsOf(doc, dur), want) : null;
    const s = Math.round(join?.at ?? Math.max(0, Math.min(want, dur - t.len)));
    const e = Math.min(dur, s + t.len);
    return { s, e, row: rowFor(probeFor(t), blocks(), { s, e }, 0) };
  };

  const whole = async (key: string): Promise<string[]> => {
    const [had] = wholeOf(all(), key);
    if (had) {
      io.pick([had.id]);
      return [had.id];
    }
    const t = lookThing(entryOf(key)!);
    const spot = spotAt(t, io.time(), false);
    const before = new Set(all().map((k) => k.id));
    const span = { start_ms: spot.s, end_ms: spot.e };
    const doc = await run({ op: "add_look", look: key, ...span, whole: true });
    const ids = (doc?.looks ?? []).map((k) => k.id).filter((id) => !before.has(id));
    if (ids.length) io.pick(ids);
    return ids;
  };

  const boxes = async (ids: readonly string[]): Promise<void> => {
    const bare = all().filter((k) => ids.includes(k.id) && !k.rect && needsBox(k.look));
    await run(oneOp(bare.map((k) => ({ op: "update_look", id: k.id, rect: boxAt(k.start_ms) }))));
  };

  return {
    boxAt,
    boxed: (t: Thing, ms: number): Thing =>
      t.id === "look" && !t.rect && needsBox(t.look!) ? { ...t, rect: boxAt(ms) } : t,
    boxes,
    add: (
      key: string,
      { at = io.time(), rect, like }: { at?: number; rect?: Rect4; like?: string } = {},
    ): Promise<string[]> =>
      inTurn(async () => {
        const e = entryOf(key);
        if (!e) return [];
        if (e.whole) return whole(key);
        const t = key === FREE_TEXT ? textThing(textOf(like ?? "") ?? FIRST_TEXT) : lookThing(e, rect);
        return place(t, spotAt(t, at, e.place === "cut"));
      }),
    addMade: (t: Thing, at = io.time()): Promise<string[]> =>
      inTurn(() => place(t, spotAt(t, at, entryOf(t.look!)?.place === "cut"))),
    mix: (key: string, at = io.time()): Promise<string[]> =>
      inTurn(async () => {
        const m = mixOf(key);
        if (!m) return [];
        const cut = m.parts.some((q) => entryOf(q.look)?.place === "cut");
        return place(mixThing(m), spotAt(mixThing(m), at, cut));
      }),
    setWhole: (id: string, on: boolean): Promise<void> =>
      inTurn(async () => {
        const k = all().find((q) => q.id === id);
        if (!k || k.whole === on) return;
        if (on) return void (await run({ op: "update_look", id, whole: true }));
        const t = lookThing(entryOf(k.look)!);
        const own = k.end_ms - k.start_ms >= MIN_LEN;
        const span = own ? { s: k.start_ms, e: k.end_ms } : spotAt(t, io.time(), false);
        const layer = rowFor(probeFor(t), blocks(), span, 0);
        await run({ op: "update_look", id, whole: false, start_ms: span.s, end_ms: span.e, layer });
        io.show(span);
      }),
    swap: async (ids: readonly string[], key: string): Promise<void> => {
      const next = entryOf(key);
      if (!next) return;
      const ops = all()
        .filter((k) => ids.includes(k.id) && k.look !== key)
        .map((k): EditOp => {
          const was = entryOf(k.look);
          const kept = was && Math.abs(k.end_ms - k.start_ms - naturalMs(was)) > 1;
          const end_ms = Math.min(io.dur(), k.start_ms + naturalMs(next));
          const box = needsBox(key) && !k.rect ? { rect: boxAt(k.start_ms) } : {};
          return { op: "update_look", id: k.id, look: key, ...(!kept && !k.whole && { end_ms }), ...box };
        });
      await run(oneOp(ops));
    },
    swapMade: async (ids: readonly string[], t: Thing): Promise<void> => {
      const mine = all().filter((k) => ids.includes(k.id));
      await run(oneOp(mine.flatMap((k) => swapMadeOps(k, t, io.dur()))));
    },
    swapGraphic: async (ids: readonly string[], key: string): Promise<void> => {
      const mine = all().flatMap((k) => (ids.includes(k.id) && isGraphic(k) ? k : []));
      await run(oneOp(mine.flatMap((k) => swapGraphicOps(k, key, io.dur()))));
    },
    reset: async (ids: readonly string[]): Promise<void> => {
      const mine = all().filter((k) => ids.includes(k.id));
      await run(oneOp(mine.flatMap(resetOps)));
    },
    front: async (id: string): Promise<void> => {
      const k = all().find((q) => q.id === id);
      const b = blocks().find((q) => q.id === id);
      if (!k || !b) return;
      const over = blocks().filter((o) => o.track === "effect" && o.id !== id && o.s < b.e && o.e > b.s);
      const layer = Math.max(...over.map((o) => o.row), 0) + 1;
      await run({ op: "update_look", id, layer });
    },
  };
}

export type LookEdits = ReturnType<typeof makeLooks>;
