import { describe, expect, it } from "vitest";
import { TEXT_SIZE_FRACS, type TextAnchor, type TextItem } from "../../../shared/edit";
import { layOne } from "./textPreview";

const item = (pos: TextAnchor, size: TextItem["size"]): TextItem => ({
  id: "t0",
  start_ms: 1000,
  end_ms: 5000,
  kind: "title",
  text: "How we ship a release every week",
  sub: "Role",
  style: "plate",
  pos,
  offset: [0, 0],
  size,
  anim_in: "fade",
  anim_out: "fade",
  in_ms: 1200,
  out_ms: 800,
  easing: "smooth",
});

describe("a long title", () => {
  it.each([
    [1080, 1920],
    [1080, 1080],
    [720, 1280],
  ])("is made to fit a %i x %i frame", (ow, oh) => {
    for (const row of ["top", "mid", "bottom"])
      for (const col of ["left", "center", "right"]) {
        const pos = `${row}_${col}` as TextAnchor;
        const [x, , w] = layOne(item(pos, "l"), [239, 68, 68], ow, oh, 3000)!.plate;
        expect(x, pos).toBeGreaterThanOrEqual(0);
        expect(x + w, pos).toBeLessThanOrEqual(ow);
      }
  });

  it("is left alone in a wide frame", () => {
    const l = layOne(item("mid_center", "m"), [239, 68, 68], 1920, 1080, 3000)!;
    expect(l.fontPx).toBe(1080 * TEXT_SIZE_FRACS.m);
  });
});
