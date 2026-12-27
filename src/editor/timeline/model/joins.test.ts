import { describe, expect, it } from "vitest";
import type { EditDoc } from "../../../shared/edit";
import { look } from "../../../shared/looks/look.fixture";
import { DOC } from "../../shell/shellFixture";
import { cutAt, joinNear, joinsOf } from "./joins";

const clip = (id: string, src_in_ms: number, src_out_ms: number) => ({
  id,
  src_in_ms,
  src_out_ms,
  transition_in_ms: 0,
});
const doc = (over: Partial<EditDoc>): EditDoc => ({ ...DOC, ...over });

describe("where one piece of film meets the next", () => {
  it("is between two clips, and behind a part that was taken out", () => {
    const d = doc({
      clips: [clip("a", 0, 4000), clip("b", 9000, 12_000)],
      cuts: [{ id: "c", start_ms: 1000, end_ms: 2000 }],
    });
    expect(joinsOf(d, 20_000)).toEqual([
      { from: 4000, at: 9000 },
      { from: 1000, at: 2000 },
    ]);
  });

  it("is not where a cut only shortens the start or the end", () => {
    const cuts = [
      { id: "a", start_ms: 0, end_ms: 2000 },
      { id: "b", start_ms: 18_000, end_ms: 20_000 },
    ];
    expect(joinsOf(doc({ cuts }), 20_000)).toEqual([]);
  });

  it("is found from either side, but only close by", () => {
    const joins = [
      { from: 4000, at: 9000 },
      { from: 12_000, at: 12_000 },
    ];
    expect(joinNear(joins, 3000)?.at).toBe(9000);
    expect(joinNear(joins, 10_400)?.at).toBe(9000);
    expect(joinNear(joins, 11_900)?.at).toBe(12_000);
    expect(joinNear(joins, 6500)).toBeNull();
    expect(joinNear([], 0)).toBeNull();
  });

  it("knows the effect that changes over there", () => {
    const looks = [
      look("k", "tilt", 9000, 9900),
      look("c", "page-turn", 9020, 9900),
      look("w", "whip", 9000, 9900, { whole: true }),
    ];
    expect(cutAt(looks, 9000)?.id).toBe("c");
    expect(cutAt(looks, 5000)).toBeUndefined();
  });
});
