import { expect, it } from "vitest";
import type { Caption } from "../../../shared/edit";
import type { CaptionStyle } from "../../../hud/settings/settings";
import { layoutCaption } from "./captionPreview";

const LONG: Caption = {
  id: "c0",
  start_ms: 1000,
  end_ms: 3000,
  text: "forty two characters fill one caption line and then a second one",
  words: [],
};
const styled = (size: CaptionStyle["size"]) =>
  ({ size, font_pct: 0, position: "bottom", animation: "fade", animation_ms: 120 }) as CaptionStyle;

it.each([
  [1080, 1920],
  [1080, 1080],
  [1440, 1080],
  [720, 1280],
])("keeps a full line inside a %i x %i frame", (ow, oh) => {
  for (const size of ["s", "m", "l"] as const) {
    const [x, , w] = layoutCaption(LONG, styled(size), ow, oh, 2000).pill;
    expect(x, size).toBeGreaterThanOrEqual(0);
    expect(x + w, size).toBeLessThanOrEqual(ow);
  }
});
