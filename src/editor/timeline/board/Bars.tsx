import type { PointerEvent, RefObject } from "react";
import type { Engine } from "../engine/Engine";
import type { Parts } from "./placeParts";

function follow(e: PointerEvent<HTMLElement>, move: (q: globalThis.PointerEvent) => void) {
  const el = e.currentTarget;
  el.setPointerCapture(e.pointerId);
  el.addEventListener("pointermove", move);
  const done = () => el.removeEventListener("pointermove", move);
  el.addEventListener("lostpointercapture", done, { once: true });
}

export function SideBar({ line, parts }: { line: Engine | null; parts: RefObject<Parts> }) {
  const slide = (e: PointerEvent<HTMLElement>) => {
    const { map, thumb } = parts.current;
    if (!line || !map || !thumb || e.button) return;
    const { view } = line;
    const all = map.getBoundingClientRect();
    const now = thumb.getBoundingClientRect();
    const span = view.w / view.toScale;
    const go = (at: number) => {
      view.scrollTo(at);
      line.wake();
    };
    if (e.clientX < now.left || e.clientX > now.right)
      go(((e.clientX - all.left) / all.width) * view.dur - span / 2);
    const [from, grab] = [view.toAt, e.clientX];
    const per = (view.dur - span) / Math.max(1, all.width - now.width);
    follow(e, (q) => go(from + (q.clientX - grab) * per));
  };
  return (
    <div className="e-map" ref={(el) => void (parts.current.map = el)} onPointerDown={slide}>
      <div ref={(el) => void (parts.current.thumb = el)} />
    </div>
  );
}

export function UpDownBar({ line, parts }: { line: Engine | null; parts: RefObject<Parts> }) {
  const roll = (e: PointerEvent<HTMLElement>) => {
    if (!line || e.button) return;
    const { view } = line;
    const [from, grab, h] = [view.y, e.clientY, e.currentTarget.offsetHeight];
    follow(e, (q) => {
      view.rollTo(from + ((q.clientY - grab) / Math.max(1, view.room - h)) * view.bottom);
      line.wake();
    });
  };
  return <div className="e-vbar" ref={(el) => void (parts.current.vbar = el)} onPointerDown={roll} />;
}
