import { describe, expect, it } from "vitest";
import type { BackgroundSettings } from "../../settings/settings";
import { LIGHT, PLAIN, drawnPaper, gradientPicture, lightOf } from "./paper";

const bg = (p: Partial<BackgroundSettings>) => p as BackgroundSettings;

describe("paper", () => {
  it("draws a solid and a gradient without asking the app for a picture", () => {
    const solid = drawnPaper(bg({ kind: "solid", solid: [10, 20, 30] }));
    expect(decodeURIComponent(solid!)).toContain("rgb(10,20,30)");
    const two = drawnPaper(
      bg({ kind: "gradient", gradient_from: [1, 2, 3], gradient_to: [4, 5, 6], gradient_angle_deg: 90 }),
    );
    expect(two).toBe(
      gradientPicture(
        [
          [1, 2, 3],
          [4, 5, 6],
        ],
        90,
      ),
    );
  });

  it("is safe inside a quoted CSS url", () => {
    expect(PLAIN).toMatch(/^data:image\/svg\+xml,/);
    expect(PLAIN).not.toMatch(/["#\\\s]/);
  });

  it("lights the card with cool blue behind the plain wallpaper, else with the wallpaper itself", () => {
    expect(lightOf(PLAIN)).toBe(LIGHT);
    expect(lightOf("data:other")).toBe("data:other");
  });
});
