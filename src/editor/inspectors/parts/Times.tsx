import { TimeField } from "../../controls/Controls";
import type { Span } from "../../timeline/model/blocks";
import { MIN_LEN } from "../../timeline/model/place";

const between = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

export function Times({
  s,
  e,
  room,
  onStart,
  onEnd,
}: Span & { room: Span | null; onStart: (ms: number) => void; onEnd: (ms: number) => void }) {
  if (!room) return null;
  const least = Math.min(MIN_LEN, e - s);
  const send = (now: number, next: number, to: (ms: number) => void) => {
    if (Math.round(next) !== now) to(Math.round(next));
  };
  return (
    <div className="e-times">
      <TimeField label="Start" value={s} onChange={(v) => send(s, between(v, room.s, e - least), onStart)} />
      <TimeField label="End" value={e} onChange={(v) => send(e, between(v, s + least, room.e), onEnd)} />
    </div>
  );
}
