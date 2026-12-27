import { lookNext, lookOpen, lookStop } from "../../../shared/ipc/targets";

const AGAIN_MS = 2000;

let last = 0;
const nextNumber = () => (last = Math.max(last + 1, Date.now()));

// Shows a target until the answer is called. `show` gets every new picture, and null when there is
// none any more; the target is then looked for again every now and then.
export function watch(target: string, maxW: number, show: (jpeg: Blob | null) => Promise<void> | void) {
  let live = true;
  let id = 0;
  let timer = 0;
  const look = async () => {
    id = nextNumber();
    try {
      await lookOpen(id, target, maxW);
      while (live) {
        const jpeg = await lookNext(id);
        if (!live || !jpeg.byteLength) break;
        await show(new Blob([jpeg], { type: "image/jpeg" }));
      }
    } catch {
      // Whatever went wrong, there is no picture, and the next look may find one.
    }
    if (!live) return;
    void show(null);
    timer = window.setTimeout(look, AGAIN_MS);
  };
  void look();
  return () => {
    live = false;
    clearTimeout(timer);
    void lookStop(id).catch(() => {});
  };
}
