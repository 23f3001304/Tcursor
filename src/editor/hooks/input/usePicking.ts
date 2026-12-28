import { useCallback, useEffect, useRef, useState } from "react";
import type { EditDoc, EditOp, FilmObject, Rect4 } from "../../../shared/edit";
import { objectGlimpse } from "../../../shared/ipc/objects";
import { keepOps, objectOf } from "../../model/objects";
import { oneOp } from "../../timeline/model/blockOps";

// Somebody shows in the picture what an effect is for.
export interface Pick {
  // The blocks it is for, and whether they are for all but it.
  ids: readonly string[];
  rest: boolean;
  // An object that is there already and gets another shape.
  id: string | null;
  name: string;
  draft: FilmObject | null;
  // What is lit, as a white picture, once it was found. A box needs none.
  shape: string | null;
  busy: boolean;
  why: string;
}

export interface Picking {
  pick: Pick | null;
  begin: (ids: readonly string[], rest: boolean, object?: string) => void;
  // A place on the screen: `on` for one that belongs to it.
  point: (at: [number, number], on: boolean) => void;
  box: (rect: Rect4) => void;
  person: () => void;
  change: (v: { name?: string; round?: number }) => void;
  done: () => void;
  stop: () => void;
}

const NOTHING = "Nothing was found there. Try another place on it.";
const NO_FILM = "This part of the film has no recording. Go to a moment that shows it.";
const EMPTY = { id: "", name: "", start_ms: 0, end_ms: 0 };

type Spot = [number, number, number];

const inside = ([x, y]: Spot, [l, t, w, h]: Rect4) => x >= l && x <= l + w && y >= t && y <= t + h;

export function usePicking(a: {
  folder: string;
  doc: EditDoc | null;
  sel: string | null;
  now: () => number;
  onSeek: (ms: number) => void;
  onStill: () => void;
  applyOp: (op: EditOp) => Promise<EditDoc | null>;
}): Picking {
  const [pick, setPick] = useState<Pick | null>(null);
  const latest = useRef(a);
  latest.current = a;
  const held = useRef(pick);
  held.current = pick;
  const turn = useRef(0);
  // The click that a card or a button was found with.
  const clicked = useRef<Spot | null>(null);

  const stop = useCallback(() => {
    turn.current++;
    setPick(null);
  }, []);
  const { sel } = a;
  useEffect(() => {
    if (held.current && !(sel && held.current.ids.includes(sel))) stop();
  }, [sel, stop]);

  const on = pick !== null;
  useEffect(() => {
    if (!on) return;
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && stop();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [on, stop]);

  const look = async (draft: FilmObject, corners: boolean) => {
    const own = ++turn.current;
    const recorded = latest.current.doc?.clip_ms || Infinity;
    if (draft.at_ms > recorded) {
      setPick((p) => p && { ...p, draft: null, shape: null, busy: false, why: NO_FILM });
      return;
    }
    setPick((p) => p && { ...p, draft, busy: true, why: "" });
    const lit = await objectGlimpse(latest.current.folder, draft, corners).catch((e: unknown) => String(e));
    if (own !== turn.current) return;
    setPick((p) => {
      if (!p) return p;
      if (typeof lit === "string") return { ...p, draft: null, shape: null, busy: false, why: lit };
      const seen = lit.object.kind === "box" || lit.shape;
      return { ...p, draft: lit.object, shape: lit.shape, busy: false, why: seen ? "" : NOTHING };
    });
  };

  const begin = (ids: readonly string[], rest: boolean, object?: string) => {
    const { doc, onStill, onSeek } = latest.current;
    const old = doc ? objectOf(doc, object) : undefined;
    onStill();
    turn.current++;
    clicked.current = null;
    const fresh = { id: old?.id ?? null, name: old?.name ?? "", draft: old ?? null };
    setPick({ ids, rest, ...fresh, shape: null, busy: false, why: "" });
    if (!old) return;
    onSeek(old.at_ms);
    void look(old, false);
  };

  // The clicks that a new one goes on from. They belong to the moment they were set at. Another click on a card that
  // was found with one means something on that card.
  const earlier = (at_ms: number, at: Spot): Spot[] => {
    const old = held.current?.draft;
    if (!old || old.at_ms !== at_ms || old.of !== "screen") return [];
    if (old.kind === "thing") return old.points ?? [];
    return clicked.current && old.rect && inside(at, old.rect) ? [clicked.current] : [];
  };
  const point = ([x, y]: [number, number], on: boolean) => {
    const at_ms = Math.round(latest.current.now());
    const before = earlier(at_ms, [x, y, 1]);
    if (!before.length && held.current?.draft?.kind === "box" && !on) return;
    const points = [...before, [x, y, on || !before.length ? 1 : 0] as Spot];
    clicked.current = before.length ? null : points[0];
    void look({ ...EMPTY, of: "screen", kind: "thing", at_ms, points }, true);
  };
  const box = (rect: Rect4) => {
    clicked.current = null;
    void look({ ...EMPTY, of: "screen", kind: "box", at_ms: Math.round(latest.current.now()), rect }, true);
  };
  const person = () =>
    void look({ ...EMPTY, of: "cam", kind: "person", at_ms: Math.round(latest.current.now()) }, false);

  const change = ({ name, round }: { name?: string; round?: number }) =>
    setPick((p) => {
      if (!p) return p;
      const draft = p.draft && round !== undefined ? { ...p.draft, round } : p.draft;
      return { ...p, draft, name: name ?? p.name };
    });

  const done = () => {
    const { doc, applyOp } = latest.current;
    const p = held.current;
    if (!doc || !p?.draft || p.busy || p.why) return;
    const own = p.name.trim() || (p.draft.kind === "person" ? "Me" : "");
    const op = oneOp(keepOps(doc, p.ids, { ...p, draft: { ...p.draft, name: own } }));
    stop();
    if (op) void applyOp(op);
  };
  return { pick, begin, point, box, person, change, done, stop };
}
