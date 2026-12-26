import { useEffect, useRef, useState, type MouseEvent, type PointerEvent } from "react";
import type { Engine } from "../engine/Engine";
import { carryOver, landIt } from "../engine/pointer/carry";
import { probeFor, type Spot, type Thing } from "../model/things";

const FAR = 6;
const LEAN = 10;
const [HALF_W, HALF_H] = [52, 38];

interface Held {
  thing: Thing;
  x: number;
  y: number;
  last: number;
  far: boolean;
}

export function useCarry(line: Engine | null, land: (thing: Thing, spot: Spot) => void, done?: () => void) {
  const chip = useRef<HTMLDivElement>(null);
  const held = useRef<Held | null>(null);
  const carried = useRef(false);
  const [pulled, setPulled] = useState<Thing | null>(null);

  const drop = () => {
    held.current = null;
    setPulled(null);
    if (line) carryOver(line, null);
  };
  const latest = useRef(drop);
  latest.current = drop;
  useEffect(() => {
    if (!pulled) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      latest.current();
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [pulled]);

  const move = (e: PointerEvent) => {
    const h = held.current;
    if (!h) return;
    if (!h.far && Math.hypot(e.clientX - h.x, e.clientY - h.y) > FAR) {
      h.far = carried.current = true;
      setPulled(h.thing);
    }
    if (!h.far || !line) return;
    const over = carryOver(line, { probe: probeFor(h.thing), name: h.thing.name }, e);
    const el = chip.current;
    if (!el) return;
    const lean = Math.max(-LEAN, Math.min(LEAN, e.clientX - h.last));
    h.last = e.clientX;
    el.style.transform = `translate(${e.clientX - HALF_W}px, ${e.clientY - HALF_H}px) rotate(${lean}deg) scale(${over ? 0.35 : 1})`;
    el.style.opacity = over ? "0" : "1";
  };
  return {
    chip,
    pulled,
    drop,
    isFar: () => !!held.current?.far,
    bind: (thing: Thing) => ({
      onPointerDown: (e: PointerEvent<HTMLElement>) => {
        carried.current = false;
        if (e.button) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        held.current = { thing, x: e.clientX, y: e.clientY, last: e.clientX, far: false };
      },
      onPointerMove: move,
      onPointerUp: () => {
        const far = held.current?.far;
        const spot = far && line ? landIt(line) : null;
        held.current = null;
        if (!far) return;
        drop();
        if (spot) land(thing, spot);
        done?.();
      },
      onPointerCancel: () => {
        carried.current = false;
        drop();
      },
      // INVARIANT: letting go of a drag also clicks the card it started on. That click must not
      // reach the card, or everything dropped is added a second time.
      onClickCapture: (e: MouseEvent) => {
        if (!carried.current) return;
        carried.current = false;
        e.stopPropagation();
      },
    }),
  };
}

export type Carry = ReturnType<typeof useCarry>;
export type CarryGrip = ReturnType<Carry["bind"]>;
