import { describe, expect, it, vi } from "vitest";
import { inside } from "./morph";

vi.mock("@tauri-apps/api/window", () => ({}));
vi.mock("../../shared/ipc", () => ({}));

describe("inside", () => {
  const screen = { at: 0, size: 1040 };

  it("leaves a window that fits where it is", () => {
    expect(inside({ at: 300, size: 548 }, screen)).toBe(300);
  });

  it("moves a window that would run off the far edge just far enough", () => {
    expect(inside({ at: 900, size: 548 }, screen)).toBe(1040 - 548);
  });

  it("works on a monitor that starts left of zero, and never passes its near edge", () => {
    expect(inside({ at: -2000, size: 380 }, { at: -1920, size: 1920 })).toBe(-1920);
    expect(inside({ at: 10, size: 900 }, { at: 0, size: 700 })).toBe(0);
  });
});
