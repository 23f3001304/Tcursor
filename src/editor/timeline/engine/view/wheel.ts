export interface WheelLike {
  deltaX: number;
  deltaY: number;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
  timeStamp: number;
}

export type WheelMove = { kind: "zoom"; by: number } | { kind: "side"; px: number };

const GESTURE_MS = 180;
const SOFTNESS = 280;

export class WheelReader {
  private sideways = false;
  private last = -Infinity;

  read(e: WheelLike): WheelMove {
    if (e.timeStamp - this.last > GESTURE_MS) this.sideways = Math.abs(e.deltaX) > Math.abs(e.deltaY);
    this.last = e.timeStamp;
    const pinch = e.ctrlKey || e.metaKey;
    if (!pinch && this.sideways) return { kind: "side", px: e.deltaX };
    if (!pinch && e.shiftKey) return { kind: "side", px: e.deltaY || e.deltaX };
    return { kind: "zoom", by: Math.exp(-e.deltaY / SOFTNESS) };
  }
}
