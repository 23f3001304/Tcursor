import { useEffect, useLayoutEffect, type RefObject } from "react";
import { useMotionValue, useTransform, type MotionValue } from "motion/react";

const EDGE_PX = 12;
const GRIP_PX = 8;
const FADE_PX = 10;
const VALUE_INSET_PX = 5;

export interface GripRoom {
  wide: number;
  name: number;
  value: number;
}

const share = (v: number) => Math.max(0, Math.min(1, v));

export function gripShown(x: number, { wide, name, value }: GripRoom): number {
  const pastName = name ? share((x - name - EDGE_PX - FADE_PX) / FADE_PX) : 1;
  if (!value) return pastName;
  const left = wide - EDGE_PX - value;
  const right = wide - EDGE_PX + GRIP_PX;
  const clear = Math.max((left - x) / FADE_PX, (x - right) / (wide - right));
  return Math.min(pastName, share(clear));
}

export function useGrip(
  box: RefObject<HTMLElement | null>,
  at: MotionValue<number>,
  text: string,
): MotionValue<number> {
  const room = useMotionValue<GripRoom>({ wide: 0, name: 0, value: 0 });
  // INVARIANT: `grip` stands before the effects that measure. It starts to listen in an effect of its
  // own, and a size that is set before that never reaches it.
  const grip = useTransform(() => gripShown(at.get() * room.get().wide, room.get()));
  const read = () => {
    const el = box.current;
    if (!el) return;
    const value = el.querySelector<HTMLElement>(".e-val, .e-val-edit")?.offsetWidth ?? 0;
    room.set({
      wide: el.clientWidth,
      name: el.querySelector<HTMLElement>(".e-fl-name")?.offsetWidth ?? 0,
      value: Math.max(0, value - 2 * VALUE_INSET_PX),
    });
  };
  useLayoutEffect(read, [text]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (typeof ResizeObserver === "undefined") return;
    const watch = new ResizeObserver(read);
    watch.observe(box.current!);
    return () => watch.disconnect();
  }, []); // eslint-disable-line react-hooks/exhaustive-deps
  return grip;
}
