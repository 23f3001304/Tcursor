import { describe, expect, it } from "vitest";
import { sectionsFor, shownSection } from "./sections";

describe("the camera page", () => {
  it("is only there when the recording has a webcam", () => {
    expect(sectionsFor(true).map((s) => s.id)).toContain("camera");
    expect(sectionsFor(false).map((s) => s.id)).not.toContain("camera");
  });
  it("gives way to the background when it was the last page open", () => {
    expect(shownSection("camera", false)).toBe("background");
    expect(shownSection("camera", true)).toBe("camera");
    expect(shownSection("layout", false)).toBe("layout");
  });
});
