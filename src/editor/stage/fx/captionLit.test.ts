import { expect, it } from "vitest";
import type { CaptionStyle } from "../../../hud/settings/settings";
import { litColor } from "./captionLit";

type Rgb = [number, number, number];

const on = (pill_color: Rgb, pill_alpha: number, highlight_color: Rgb | null = null) =>
  ({ pill: true, pill_color, pill_alpha, highlight_color }) as CaptionStyle;

// The same table stands in `lit_tests.rs`: the preview and the export show the same colour.
it.each<[Rgb, Rgb, number, Rgb]>([
  [[59, 107, 255], [0, 0, 0], 80, [118, 151, 255]],
  [[239, 68, 68], [0, 0, 0], 80, [243, 115, 115]],
  [[250, 204, 21], [0, 0, 0], 80, [250, 204, 21]],
  [[250, 204, 21], [255, 255, 255], 100, [138, 112, 12]],
  [[59, 107, 255], [0, 0, 0], 62, [157, 181, 255]],
])("makes %j readable on a box of %j", (accent, box, alpha, wants) => {
  expect(litColor(on(box, alpha), accent)).toEqual(wants);
});

it("leaves a colour alone that was picked, and one without a box", () => {
  expect(litColor(on([0, 0, 0], 62, [10, 10, 10]), [59, 107, 255])).toEqual([10, 10, 10]);
  expect(litColor({ ...on([0, 0, 0], 62), pill: false }, [59, 107, 255])).toEqual([59, 107, 255]);
});
