import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { frameOf, msOf } from "./frames";
import { AHEAD, LATE, Player, type ReelPort } from "./player";

interface Pic {
  name: string;
  close: () => void;
}

let open: Set<string>;
let runs: { id: number; from: number; send: (frame: number | null) => void; fail: () => void }[];
let asked: number[];
let stopped: number[];
let ids: number;

// An engine that hands over a picture only when the test says so.
const port: ReelPort<Pic> = {
  open: async (id, _folder, outMs) => {
    const waiting: { yes: (b: ArrayBuffer) => void; no: (e: Error) => void }[] = [];
    const ready: ArrayBuffer[] = [];
    queues.set(id, { waiting, ready });
    runs.push({
      id,
      from: frameOf(outMs),
      send: (frame) => {
        const buf = new ArrayBuffer(frame === null ? 0 : 6);
        if (frame !== null) new DataView(buf).setUint32(0, frame, true);
        if (frame !== null) new DataView(buf).setUint8(4, id);
        const next = waiting.shift();
        if (next) next.yes(buf);
        else ready.push(buf);
      },
      fail: () => waiting.splice(0).forEach((w) => w.no(new Error("no"))),
    });
  },
  next: (id, outMs) => {
    asked.push(frameOf(outMs));
    const q = queues.get(id)!;
    const now = q.ready.shift();
    return now ? Promise.resolve(now) : new Promise((yes, no) => q.waiting.push({ yes, no }));
  },
  stop: async (id) => void stopped.push(id),
  decode: async (jpeg) => {
    const name = `${new DataView(jpeg).getUint8(0)}#${pictures++}`;
    open.add(name);
    return { name, close: () => open.delete(name) };
  },
};
const queues = new Map<
  number,
  { waiting: { yes: (b: ArrayBuffer) => void; no: (e: Error) => void }[]; ready: ArrayBuffer[] }
>();
let pictures = 0;

const settle = async () => {
  for (let i = 0; i < 40; i++) await Promise.resolve();
};
const make = () =>
  new Player<Pic>(
    port,
    () => {},
    () => ++ids,
  );
const feed = async (run: number, from: number, to: number) => {
  for (let f = from; f <= to; f++) runs[run].send(f);
  await settle();
};
const runOf = (p: Pic | null) => (p ? Number(p.name.split("#")[0]) : null);

beforeEach(() => {
  [open, runs, asked, stopped, ids] = [new Set(), [], [], [], 0];
  queues.clear();
});
afterEach(() => vi.useRealTimers());

describe("the clock of the pictures", () => {
  it("counts like the export, and back again", () => {
    expect([0, 16, 17, 1000, 1016].map(frameOf)).toEqual([0, 0, 1, 60, 60]);
    for (let f = 0; f < 600; f++) expect(frameOf(msOf(f))).toBe(f);
  });
});

describe("Player", () => {
  it("fetches a supply ahead of the playhead and then waits for it to move", async () => {
    const p = make();
    p.start("f", 1, 1000);
    await settle();
    await feed(0, 60, 60 + AHEAD + 8);
    const before = asked.length;
    await settle();
    expect(asked.length).toBe(before);
    expect(open.size).toBeLessThanOrEqual(AHEAD + 2);
    p.at(msOf(70));
    await settle();
    expect(asked.length).toBeGreaterThan(before);
  });

  it("shows the newest picture that is not in the future and lets go of the ones before", async () => {
    const p = make();
    p.start("f", 1, 0);
    await settle();
    runs[0].send(1);
    runs[0].send(0);
    runs[0].send(4);
    await settle();
    expect(p.at(msOf(3))).toBe(p.still(1, 1));
    expect(p.still(1, 0)).toBeNull();
    expect(p.at(msOf(4))).toBe(p.still(1, 4));
    expect(open.size).toBe(1);
  });

  it("would rather show nothing than an old picture, unless told to keep it up", async () => {
    const p = make();
    p.start("f", 1, 0);
    await settle();
    await feed(0, 0, 0);
    expect(p.at(msOf(LATE))).not.toBeNull();
    expect(p.at(msOf(LATE + 1))).toBeNull();
    expect(p.at(msOf(LATE + 1), true)).toBe(p.still(1, 0));
  });

  it("keeps showing the pictures from before an edit until the new ones are there", async () => {
    const p = make();
    p.start("f", 1, 0);
    await settle();
    await feed(0, 0, 10);
    p.start("f", 2, msOf(5));
    await settle();
    expect(runOf(p.at(msOf(5)))).toBe(1);
    expect(p.still(2, 5)).toBeNull();
    await feed(1, 7, 8);
    expect(runOf(p.at(msOf(6)))).toBe(1);
    expect(runOf(p.at(msOf(7)))).toBe(2);
    expect(open.size).toBe(2);
  });

  it("knows which moments the current run will reach by itself", async () => {
    const p = make();
    expect(p.covers(1, 0)).toBe(false);
    p.start("f", 1, 1000);
    expect([p.covers(1, 60), p.covers(1, 100), p.covers(1, 59), p.covers(1, 500)]).toEqual([
      true,
      true,
      false,
      false,
    ]);
    expect(p.covers(2, 60)).toBe(false);
  });

  it("has the pictures ready where a resting playhead moved to, without keeping all it passed", async () => {
    const p = make();
    p.start("f", 1, 0);
    await settle();
    await feed(0, 0, AHEAD + 2);
    const before = asked.length;
    p.aim(msOf(80));
    await settle();
    expect(asked.slice(before)).toContain(80);
    expect(p.ready(1, 80)).toBe(false);
    await feed(0, 80, 90);
    expect([p.ready(1, 80), p.covers(1, 80), p.covers(1, 40)]).toEqual([true, true, false]);
    for (let f = 81; f < 400; f++) {
      p.aim(msOf(f));
      await feed(0, f + 10, f + 10);
    }
    expect(p.still(1, 399)).not.toBeNull();
    expect(open.size).toBeLessThan(LATE + 14);
  });

  it("does not wait for a picture that the engine has left out", async () => {
    const p = make();
    p.start("f", 1, 0);
    await settle();
    await feed(0, 0, 0);
    expect(p.ready(1, 4)).toBe(false);
    await feed(0, 8, 8);
    expect(p.ready(1, 4)).toBe(true);
  });

  it("gives up on a run that failed or brought nothing, and allows another try later", async () => {
    vi.useFakeTimers();
    for (const end of ["fail", "nothing"] as const) {
      const p = make();
      p.start("f", 1, 0);
      await settle();
      const run = runs[runs.length - 1];
      if (end === "fail") run.fail();
      else run.send(null);
      await settle();
      expect(p.ready(1, 0)).toBe(true);
      expect(p.at(0)).toBeNull();
      expect(p.covers(1, 0)).toBe(true);
      vi.advanceTimersByTime(3001);
      expect(p.covers(1, 0)).toBe(false);
    }
  });

  it("closes every picture and stops the engine when it is done", async () => {
    const p = make();
    p.start("f", 1, 0);
    await settle();
    await feed(0, 0, 5);
    p.start("f", 2, 0);
    await settle();
    await feed(1, 0, 3);
    p.close();
    runs[1].send(4);
    await settle();
    expect(open.size).toBe(0);
    expect(stopped).toEqual([2]);
  });
});
