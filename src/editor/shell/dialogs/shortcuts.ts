import type { KeyAction } from "../../model/keymap";

export interface Shortcut {
  keys: string[];
  and?: string;
  does: string;
}

export const KEY_ROWS: Record<NonNullable<KeyAction>, Shortcut> = {
  play: { keys: ["Space"], does: "Play or pause" },
  back: { keys: ["←"], does: "One step back" },
  forward: { keys: ["→"], does: "One step on, or a second with Shift" },
  ask: { keys: ["Ctrl", "K"], does: "Ask, or find anything" },
  overlay: { keys: ["?"], does: "Show this list" },
  add: { keys: ["A"], does: "Everything you can add" },
  zoom: { keys: ["Z"], does: "Zoom" },
  text: { keys: ["T"], does: "Title" },
  split: { keys: ["S"], does: "Split at the playhead" },
  duplicate: { keys: ["Ctrl", "D"], does: "Duplicate" },
  all: { keys: ["Ctrl", "A"], does: "Pick all of the same kind" },
  menu: { keys: ["Shift", "F10"], does: "Open the menu of what is picked" },
  delete: { keys: ["Del"], does: "Delete what is picked" },
  deselect: { keys: ["Esc"], does: "Let go of what is picked" },
  closer: { keys: ["+"], does: "Zoom in" },
  wider: { keys: ["-"], does: "Zoom out" },
  whole: { keys: ["0"], does: "Show the whole recording" },
};

export const SHORTCUTS: { name: string; rows: Shortcut[] }[] = [
  {
    name: "Anywhere",
    rows: [KEY_ROWS.play, KEY_ROWS.back, KEY_ROWS.forward, KEY_ROWS.ask, KEY_ROWS.overlay],
  },
  { name: "Add at the playhead", rows: [KEY_ROWS.add, KEY_ROWS.zoom, KEY_ROWS.text] },
  {
    name: "Edit",
    rows: [
      KEY_ROWS.split,
      KEY_ROWS.duplicate,
      KEY_ROWS.all,
      { keys: ["Shift"], and: "drag", does: "Pick several" },
      KEY_ROWS.menu,
      KEY_ROWS.delete,
      KEY_ROWS.deselect,
      { keys: ["Ctrl", "Z"], does: "Undo" },
      { keys: ["Ctrl", "Shift", "Z"], does: "Redo" },
    ],
  },
  {
    name: "Timeline",
    rows: [
      { keys: ["Wheel"], does: "Zoom in or out where you point" },
      { keys: ["Shift"], and: "wheel", does: "Move along" },
      KEY_ROWS.closer,
      KEY_ROWS.wider,
      KEY_ROWS.whole,
    ],
  },
];
