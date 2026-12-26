import { describe, expect, it } from "vitest";
import { keyAction } from "../../model/keymap";
import { KEY_ROWS, SHORTCUTS } from "./shortcuts";

const PRESS: Record<string, string> = {
  Space: " ",
  Del: "Delete",
  Esc: "Escape",
  "←": "ArrowLeft",
  "→": "ArrowRight",
};

const press = (keys: string[]) => {
  const last = keys[keys.length - 1];
  const key = PRESS[last] ?? (last.length === 1 ? last.toLowerCase() : last);
  const [ctrlKey, shiftKey] = [keys.includes("Ctrl"), keys.includes("Shift")];
  return keyAction({ key, ctrlKey, shiftKey, metaKey: false, altKey: false, repeat: false }, true);
};

describe("shortcuts", () => {
  it("lists every action of the keymap once, with the keys that really do it", () => {
    const listed = SHORTCUTS.flatMap((g) => g.rows);
    for (const [action, row] of Object.entries(KEY_ROWS)) {
      expect(press(row.keys), row.does).toBe(action);
      expect(
        listed.filter((r) => r === row),
        row.does,
      ).toHaveLength(1);
    }
  });

  it("never says the same thing twice", () => {
    const does = SHORTCUTS.flatMap((g) => g.rows.map((r) => r.does));
    expect(new Set(does).size).toBe(does.length);
  });
});
