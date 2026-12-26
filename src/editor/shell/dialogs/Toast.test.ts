import { describe, expect, it } from "vitest";
import { toastMs } from "./Toast";
import { truncateToastText } from "./toastText";

describe("toastMs", () => {
  it("shows a short word briefly and leaves time to read a sentence, within reason", () => {
    expect(toastMs("Undone")).toBeLessThan(2000);
    const longest = toastMs(truncateToastText("a".repeat(400)));
    expect(longest).toBeGreaterThan(5000);
    expect(longest).toBeLessThan(8000);
  });
});
