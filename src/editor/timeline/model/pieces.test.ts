import { describe, expect, it } from "vitest";
import { DOC } from "../../shell/shellFixture";
import { blocksOf } from "./blocks";
import { pieceAt } from "./pieces";

const cut = (id: string, start_ms: number, end_ms: number) => ({ id, start_ms, end_ms });
const all = (...cuts: ReturnType<typeof cut>[]) => blocksOf({ ...DOC, cuts }, 20_000);

describe("pieceAt", () => {
  it("starts at the playhead and lasts four seconds", () => {
    expect(pieceAt("cut", all(), 5000, 20_000)).toEqual({ s: 5000, e: 9000 });
  });
  it("stops where the next one begins", () => {
    expect(pieceAt("cut", all(cut("a", 7000, 8000)), 5000, 20_000)).toEqual({ s: 5000, e: 7000 });
  });
  it("hands back the one already under the playhead instead of making a second", () => {
    expect(pieceAt("cut", all(cut("a", 4000, 8000)), 5000, 20_000)).toBe("a");
  });
  it("takes the last seconds when the playhead is at the very end", () => {
    expect(pieceAt("cut", all(), 20_000, 20_000)).toEqual({ s: 16_000, e: 20_000 });
  });
  it("has no answer when there is no room", () => {
    expect(pieceAt("cut", all(cut("a", 0, 19_800)), 19_900, 20_000)).toBeNull();
  });
  it("leaves other kinds out of it", () => {
    expect(pieceAt("speed", all(cut("a", 4000, 8000)), 5000, 20_000)).toEqual({ s: 5000, e: 9000 });
  });
});
