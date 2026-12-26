export interface KeyLike {
  key: string;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  repeat: boolean;
  shiftKey?: boolean;
}

export type KeyAction =
  | "play"
  | "back"
  | "forward"
  | "add"
  | "zoom"
  | "text"
  | "ask"
  | "split"
  | "duplicate"
  | "all"
  | "delete"
  | "menu"
  | "deselect"
  | "closer"
  | "wider"
  | "whole"
  | "overlay"
  | null;

export interface TargetLike {
  tagName: string;
  role: string | null;
  isContentEditable: boolean;
}

const TYPING_TAGS = new Set(["INPUT", "TEXTAREA"]);
const SPACE_OWNING_TAGS = new Set(["BUTTON", "SELECT"]);
const SPACE_OWNING_ROLES = new Set([
  "switch",
  "button",
  "checkbox",
  "radio",
  "menuitem",
  "tab",
  "combobox",
  "option",
]);
const ARROW_OWNING_ROLES = new Set([
  "radio",
  "tab",
  "slider",
  "menuitem",
  "combobox",
  "option",
  "spinbutton",
]);

const PLAIN: Record<string, Exclude<KeyAction, null>> = {
  " ": "play",
  arrowleft: "back",
  arrowright: "forward",
  a: "add",
  z: "zoom",
  t: "text",
  s: "split",
  b: "split",
  delete: "delete",
  backspace: "delete",
  contextmenu: "menu",
  escape: "deselect",
  "+": "closer",
  "=": "closer",
  "-": "wider",
  "0": "whole",
  "?": "overlay",
};
const WITH_CTRL: Record<string, Exclude<KeyAction, null>> = { k: "ask", d: "duplicate", a: "all" };
const NEEDS_PICK = new Set<KeyAction>(["delete", "duplicate", "menu"]);
const HOLDS = new Set<KeyAction>(["play", "back", "forward", "delete", "closer", "wider"]);

export function isTypingTarget(t: TargetLike): boolean {
  return t.isContentEditable || TYPING_TAGS.has(t.tagName);
}

export function ownsSpace(t: TargetLike): boolean {
  return SPACE_OWNING_TAGS.has(t.tagName) || (t.role !== null && SPACE_OWNING_ROLES.has(t.role));
}

export function keyAction(e: KeyLike, hasSel: boolean): KeyAction {
  if (e.altKey) return null;
  const k = e.key.toLowerCase();
  const ctrl = e.ctrlKey || e.metaKey;
  const action = e.shiftKey && k === "f10" ? "menu" : ((ctrl ? WITH_CTRL : PLAIN)[k] ?? null);
  if (!action || (ctrl && e.shiftKey) || (e.repeat && !HOLDS.has(action))) return null;
  return hasSel || !NEEDS_PICK.has(action) ? action : null;
}

export function resolveKeyAction(
  e: KeyLike,
  ctx: { hasSel: boolean; modalOpen: boolean; shortcutsOpen: boolean; target: TargetLike },
): KeyAction {
  const action = keyAction(e, ctx.hasSel);
  if (isTypingTarget(ctx.target)) return action === "ask" && !ctx.modalOpen ? action : null;
  if (action === "overlay") return ctx.modalOpen && !ctx.shortcutsOpen ? null : action;
  if (ctx.modalOpen) return null;
  if (action === "play" && ownsSpace(ctx.target)) return null;
  if ((action === "back" || action === "forward") && ARROW_OWNING_ROLES.has(ctx.target.role ?? ""))
    return null;
  return action;
}
