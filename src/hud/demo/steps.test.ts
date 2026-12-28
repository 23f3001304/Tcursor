import { describe, expect, it } from "vitest";
import { as, complete, KEYS, sideOf, SIDES } from "./steps";

describe("steps of a demo", () => {
  it("another act keeps the name of the thing and drops what it does not know", () => {
    const click = { do: "click", on: "Start a plan", sees: "Name" } as const;
    expect(as("type", click)).toEqual({ do: "type", on: "Start a plan", text: "" });
    expect(as("wait", click)).toEqual({ do: "wait", secs: 1 });
    expect(as("drag", click)).toEqual({ do: "drag", on: "Start a plan", by: [0.25, 0] });
    expect(as("click", as("press"))).toEqual({ do: "click", on: "" });
  });

  it("knows when something is still missing", () => {
    expect(complete({ do: "click", on: " " })).toBe(false);
    expect(complete({ do: "type", on: "Name", text: "" })).toBe(false);
    expect(complete({ do: "type", on: "Name", text: "Ada" })).toBe(true);
    expect(complete({ do: "wait", secs: 1 })).toBe(true);
    expect(complete({ do: "moment", text: "here" })).toBe(true);
  });

  it("names a way and a key in words", () => {
    for (const s of SIDES) expect(sideOf(s.by)).toBe(s.value);
    expect(sideOf([0.1, -0.4])).toBe("up");
    expect(KEYS.map((k) => k.label)).toContain("Page Down");
  });
});
