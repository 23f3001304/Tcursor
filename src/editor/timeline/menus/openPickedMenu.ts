import type { Engine } from "../engine/Engine";

export function openPickedMenu(line: Engine | null): void {
  const { state, blocks } = line ?? {};
  const block = blocks?.find((b) => state!.picks.has(b.id));
  const spot = line?.bounds(state!.picks);
  if (!line || !block || !spot) return;
  const box = line.el.getBoundingClientRect();
  const t = Math.max(block.s, Math.min(block.e, line.time()));
  line.on.menu(
    { x: box.left + (spot.l + spot.r) / 2, y: box.top + spot.t },
    { block, part: "move" },
    block.track,
    t,
  );
}
