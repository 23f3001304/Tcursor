// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { guardDrops } from "./files";

function dropped(type: string, types: string[], taken = false): Event {
  const e = new Event(type, { bubbles: true, cancelable: true });
  Object.assign(e, { dataTransfer: { types, dropEffect: "copy" } });
  if (taken) e.preventDefault();
  window.dispatchEvent(e);
  return e;
}

describe("files dropped onto the app", () => {
  guardDrops(window);

  it("never open in place of it", () => {
    for (const type of ["dragover", "drop"]) {
      const e = dropped(type, ["Files"]) as DragEvent;
      expect(e.defaultPrevented).toBe(true);
      expect(e.dataTransfer!.dropEffect).toBe("none");
    }
  });

  it("are left to a place that takes them, and words are left alone", () => {
    expect((dropped("drop", ["Files"], true) as DragEvent).dataTransfer!.dropEffect).toBe("copy");
    expect(dropped("drop", ["text/plain"]).defaultPrevented).toBe(false);
  });
});
