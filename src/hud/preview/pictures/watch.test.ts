// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { watch } from "./watch";

const ipc = vi.hoisted(() => ({
  opened: [] as { id: number; target: string }[],
  stopped: [] as number[],
  answers: [] as ((jpeg: ArrayBuffer) => void)[],
  refuse: false,
}));
vi.mock("../../../shared/ipc/targets", () => ({
  lookOpen: async (id: number, target: string) => {
    ipc.opened.push({ id, target });
    if (ipc.refuse) throw new Error("gone");
  },
  lookNext: () => new Promise<ArrayBuffer>((answer) => ipc.answers.push(answer)),
  lookStop: async (id: number) => void ipc.stopped.push(id),
}));

const settle = () => vi.advanceTimersByTimeAsync(0);
const answer = async (bytes: number) => {
  ipc.answers.shift()!(new ArrayBuffer(bytes));
  await settle();
};

beforeEach(() => {
  vi.useFakeTimers();
  Object.assign(ipc, { opened: [], stopped: [], answers: [], refuse: false });
});
afterEach(() => vi.useRealTimers());

describe("watch", () => {
  it("shows every picture and asks for the next one only after it is shown", async () => {
    const sizes: (number | undefined)[] = [];
    let drawn = () => {};
    const stop = watch("display:0", 640, (jpeg) => {
      sizes.push(jpeg?.size);
      return new Promise<void>((r) => (drawn = r));
    });
    await settle();
    await answer(3);
    expect(sizes).toEqual([3]);
    expect(ipc.answers).toHaveLength(0);
    drawn();
    await settle();
    await answer(5);
    expect(sizes).toEqual([3, 5]);
    stop();
  });

  it("a target that goes away leaves no old picture behind, and is looked for again", async () => {
    const seen: (Blob | null)[] = [];
    const stop = watch("window:0x7", 640, (jpeg) => void seen.push(jpeg));
    await settle();
    ipc.refuse = true;
    await answer(0);
    expect(seen).toEqual([null]);
    await vi.advanceTimersByTimeAsync(2000);
    expect(ipc.opened).toHaveLength(2);
    ipc.refuse = false;
    await vi.advanceTimersByTimeAsync(2000);
    expect(ipc.opened).toHaveLength(3);
    await answer(4);
    expect(seen[seen.length - 1]?.size).toBe(4);
    stop();
  });

  it("the next target gets a higher number, and nothing of the old one is shown any more", async () => {
    const [first, second] = [vi.fn(), vi.fn()];
    const stop = watch("display:0", 640, first);
    await settle();
    stop();
    const stopSecond = watch("display:1", 640, second);
    await settle();
    expect(ipc.stopped).toEqual([ipc.opened[0].id]);
    expect(ipc.opened[1].id).toBeGreaterThan(ipc.opened[0].id);
    await answer(9);
    expect(first).not.toHaveBeenCalled();
    await answer(9);
    expect(second).toHaveBeenCalledTimes(1);
    stopSecond();
  });
});
