import type { View } from "./stage/Stage";
import { example, Replay } from "./stage/take";
import type { Tide } from "./stage/tide";

export const LONG = 24;

/** The same recording as in the picture of the editor, so its blocks and what they do agree. */
const STOPS = [
  { t: 0, x: 700, y: 400 },
  { t: 3, x: 150, y: 194, key: "b1" },
  { t: 6, x: 760, y: 340 },
  { t: 9, x: 150, y: 254, key: "b2" },
  { t: 13, x: 1130, y: 672, key: "plan" },
  { t: 17, x: 1220, y: 76, key: "unit" },
  { t: 21, x: 150, y: 314, key: "b3" },
  { t: 24, x: 700, y: 400 },
];
const ZOOMS = [
  { from: 2.3, to: 5.4 },
  { from: 8.2, to: 11.2 },
  { from: 12.3, to: 14.6 },
  { from: 20.2, to: 22.8 },
];
const SAID = [
  { from: 0.4, to: 3, text: "Pick the beach you want" },
  { from: 3.3, to: 6.2, text: "and see when the water is high" },
  { from: 6.9, to: 9.8, text: "Lighthouse is early today" },
  { from: 12, to: 14.9, text: "so we plan a swim before breakfast" },
  { from: 20.2, to: 23, text: "Old Harbour is an hour later" },
];

export class Demo {
  clock = 0;
  private done = 0;
  private readonly replay = new Replay(example(STOPS, LONG), ZOOMS);

  constructor(private readonly tides: Tide[]) {}

  restart(): void {
    this.clock = this.done = 0;
    for (const tide of this.tides) tide.reset();
  }

  tick(dt: number): void {
    this.clock += dt;
    if (this.clock >= LONG) this.restart();
    for (const press of this.replay.take.presses.slice(this.done)) {
      if (press.t > this.clock) break;
      for (const tide of this.tides) tide.press(press.key);
      this.done++;
    }
  }

  view(): View {
    const { x, y, zoom } = this.replay.camera(this.clock);
    return {
      framed: 1,
      zoom,
      look: { x, y },
      cursor: { ...this.replay.path(this.clock), size: 1.6 },
      pressed: this.replay.pressed(this.clock),
    };
  }

  /** What is on the caption and effect tracks right now. */
  tracks(): { spot: number; blur: number; words: string[]; now: number } {
    const t = this.clock;
    const line = SAID.find((l) => t >= l.from && t < l.to);
    const words = line?.text.split(" ") ?? [];
    return {
      spot: t > 15.4 && t < 19.6 ? 1 : 0,
      blur: t < 7.2 ? 1 : 0,
      words,
      now: line ? Math.floor(((t - line.from) / (line.to - line.from)) * words.length) : -1,
    };
  }
}
