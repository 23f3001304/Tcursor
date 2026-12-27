import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { LookStill } from "../../../../shared/ipc";
import { Stills, stillsFor } from "./stills";

const load =
  vi.fn<(folder: string, atMs: number, looks: readonly string[], w: number) => Promise<LookStill[]>>();
const draw = async (_f: string, _t: number, looks: readonly string[]) =>
  looks.map((look) => ({ look, jpeg: "abc" }));
const asked = () => load.mock.calls.map((c) => c[2]);
const settle = () => vi.advanceTimersByTimeAsync(100);
let pics: Stills;

beforeEach(() => {
  vi.useFakeTimers();
  load.mockReset().mockImplementation(draw);
  pics = new Stills("C:/p", 1500, load);
});
afterEach(() => {
  vi.useRealTimers();
});

describe("the pictures on the cards", () => {
  it("are asked for in small groups, one group after the other", async () => {
    for (let i = 0; i < 8; i++) pics.want(`k${i}`);
    await settle();
    expect(asked().map((q) => q.length)).toEqual([6, 2]);
    expect(load.mock.calls[0].slice(0, 2)).toEqual(["C:/p", 1500]);
    expect(pics.get("k7")).toBe('url("data:image/jpeg;base64,abc")');
  });

  it("are asked for once", async () => {
    pics.want("tilt");
    pics.want("tilt");
    await settle();
    pics.want("tilt");
    await settle();
    expect(asked()).toEqual([["tilt"]]);
  });

  it("are not drawn for a card that went out of sight before its turn", async () => {
    pics.want("tilt");
    pics.want("cloth");
    pics.drop("tilt");
    await settle();
    expect(asked()).toEqual([["cloth"]]);
    pics.want("tilt");
    await settle();
    expect(asked()[1]).toEqual(["tilt"]);
  });

  it("stay wanted while another card still shows the same effect", async () => {
    pics.want("tilt");
    pics.want("tilt");
    pics.drop("tilt");
    await settle();
    expect(pics.get("tilt")).toBeDefined();
  });

  it("tell the cards when they are there", async () => {
    const call = vi.fn();
    const off = pics.subscribe(call);
    pics.want("tilt");
    await settle();
    expect(call).toHaveBeenCalledTimes(1);
    off();
    pics.want("cloth");
    await settle();
    expect(call).toHaveBeenCalledTimes(1);
  });

  it("are left out quietly when they fail, and asked for again when the page opens again", async () => {
    load.mockRejectedValueOnce(new Error("no such command"));
    pics.want("tilt");
    await settle();
    expect(pics.get("tilt")).toBeUndefined();
    pics.want("tilt");
    await settle();
    expect(load).toHaveBeenCalledTimes(1);
    pics.again();
    pics.want("tilt");
    await settle();
    expect(pics.get("tilt")).toBeDefined();
  });
});

it("keeps the pictures of a project until another one opens", () => {
  const first = stillsFor("C:/a", 0);
  expect(stillsFor("C:/a", 900)).toBe(first);
  expect(stillsFor("C:/b", 0)).not.toBe(first);
});
