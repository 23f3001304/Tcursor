import { describe, expect, it } from "vitest";
import { stored } from "./art.fixture";
import type { Art } from "./types";
import { swapChange } from "./swap";

const retold = (art: Art, id: string, text: string): Art => ({
  ...art,
  parts: art.parts.map((p) => (p.id === id ? { ...p, text } : p)),
});

describe("swapping a graphic for another", () => {
  it("takes the own words along where the other one has a place for them", () => {
    const art = retold(stored("bars", { style: "poster" }), "title", "What took the time");
    expect(swapChange(art, "columns")).toEqual({
      like: "columns",
      style: "poster",
      parts: { title: { text: "What took the time" } },
    });
  });

  it("leaves out what was never changed, so the other one shows its own example", () => {
    expect(swapChange(stored("bars"), "columns")).toEqual({ like: "columns", style: stored("bars").style });
  });

  it("takes a table along when it has enough values", () => {
    const rows = [
      { name: "Red", value: 3 },
      { name: "Blue", value: 8 },
    ];
    const art = stored("bars", { data: { rows } });
    expect(swapChange(art, "donut")!.data).toEqual({ rows });
    expect(swapChange(art, "heat")!.data).toBeUndefined();
  });

  it("keeps a background that was changed by hand", () => {
    expect(swapChange(stored("bars", { behind: { dark: 0.3 } }), "line")!.behind).toEqual({ dark: 0.3 });
    expect(swapChange(stored("bars", { behind: undefined }), "line")!.behind).toBeNull();
  });

  it("does nothing for a name that is not known", () => {
    expect(swapChange(stored("bars"), "nothing")).toBeNull();
  });
});
