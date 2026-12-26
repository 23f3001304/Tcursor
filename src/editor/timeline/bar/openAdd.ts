import type { LineUi } from "../useLineUi";

const GAP = 8;

export function openAddFrom(ui: LineUi): void {
  const b = document.querySelector(".e-btn.add")?.getBoundingClientRect();
  if (b) ui.openAdd({ x: b.left, y: b.top - GAP, up: true });
}
