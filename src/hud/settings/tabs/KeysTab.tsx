import { useState, type KeyboardEvent as KeyPress } from "react";
import { Item } from "../../../editor/controls/Controls";
import { LAYOUT_NAMES } from "../../../editor/model/layoutNames";
import type { HotkeySettings } from "../settings";
import type { TabProps } from "../SettingsPage";

type Key = keyof HotkeySettings;

const GROUPS: { name: string; keys: [Key, string][] }[] = [
  {
    name: "Hold while recording",
    keys: [
      ["zoom_hold", "Zoom in"],
      ["spotlight_hold", "Spotlight"],
      ["video_fx_hold", "Effect"],
    ],
  },
  {
    name: "Press to change the layout",
    keys: [
      ["layout_screen", LAYOUT_NAMES.screen],
      ["layout_camera", LAYOUT_NAMES.camera],
      ["layout_presenter", LAYOUT_NAMES.presenter],
      ["layout_screen_only", LAYOUT_NAMES.screen_only],
      ["layout_camera_only", LAYOUT_NAMES.camera_only],
    ],
  },
];

const ALL = GROUPS.flatMap((g) => g.keys);

type Pressed = Pick<KeyboardEvent, "key" | "ctrlKey" | "altKey" | "shiftKey">;

export function chordFromEvent(e: Pressed): string | null {
  const k = e.key.toUpperCase();
  if (!/^[A-Z0-9]$/.test(k)) return null;
  const held = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift"];
  return [...held.filter(Boolean), k].join("+");
}

export function clashOf(keys: HotkeySettings, key: Key): string | null {
  return ALL.find(([k]) => k !== key && keys[k] === keys[key])?.[1] ?? null;
}

export function KeysTab({ settings: { hotkeys }, set }: TabProps) {
  const [asking, setAsking] = useState<Key | null>(null);
  const press = (key: Key, e: KeyPress) => {
    if (asking !== key || e.key === "Tab") return;
    e.preventDefault();
    if (e.key === "Escape") return setAsking(null);
    const chord = chordFromEvent(e);
    if (!chord) return;
    set({ hotkeys: { ...hotkeys, [key]: chord } });
    setAsking(null);
  };
  return (
    <>
      {GROUPS.map((g) => (
        <Item key={g.name}>
          <h3>{g.name}</h3>
          <div className="h-keys">
            {g.keys.map(([key, name]) => {
              const clash = clashOf(hotkeys, key);
              return (
                <div key={key}>
                  <span>
                    {name}
                    {clash && <small className="e-err">Also used by {clash}</small>}
                  </span>
                  <button
                    type="button"
                    className={asking === key ? "asking" : undefined}
                    aria-label={`${name}: ${hotkeys[key]}. Press to change`}
                    onClick={() => setAsking(asking === key ? null : key)}
                    onBlur={() => setAsking(null)}
                    onKeyDown={(e) => press(key, e)}
                  >
                    {asking === key
                      ? "Press the keys"
                      : hotkeys[key].split("+").map((k) => <kbd key={k}>{k}</kbd>)}
                  </button>
                </div>
              );
            })}
          </div>
        </Item>
      ))}
      <Item>
        <p>Click a shortcut, then press the new one: a letter or a number, with Ctrl, Alt or Shift.</p>
      </Item>
    </>
  );
}
