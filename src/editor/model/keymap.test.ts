import { describe, expect, it } from "vitest";
import {
  isTypingTarget,
  keyAction,
  ownsSpace,
  resolveKeyAction,
  type KeyLike,
  type TargetLike,
} from "./keymap";

const target = (over: Partial<TargetLike> = {}): TargetLike => ({
  tagName: "DIV",
  role: null,
  isContentEditable: false,
  ...over,
});
const key = (name: string, over: Partial<KeyLike> = {}): KeyLike => ({
  key: name,
  ctrlKey: false,
  metaKey: false,
  altKey: false,
  repeat: false,
  ...over,
});
const ctx = { hasSel: true, modalOpen: false, shortcutsOpen: false, target: target() };

describe("keyAction", () => {
  it.each([
    [" ", "play"],
    ["ArrowLeft", "back"],
    ["A", "add"],
    ["z", "zoom"],
    ["t", "text"],
    ["S", "split"],
    ["b", "split"],
    ["Delete", "delete"],
    ["Backspace", "delete"],
    ["Escape", "deselect"],
    ["=", "closer"],
    ["-", "wider"],
    ["0", "whole"],
    ["?", "overlay"],
    ["q", null],
  ])("%s does %s", (name, action) => expect(keyAction(key(name), true)).toBe(action));

  it("keeps Ctrl to its own three, so undo never adds a zoom", () => {
    expect(keyAction(key("z", { ctrlKey: true }), true)).toBeNull();
    expect(keyAction(key("s", { metaKey: true }), true)).toBeNull();
    expect(keyAction(key("d", { ctrlKey: true }), true)).toBe("duplicate");
    expect(keyAction(key("a", { ctrlKey: true }), true)).toBe("all");
    expect(keyAction(key("k", { metaKey: true }), true)).toBe("ask");
    expect(keyAction(key("k", { ctrlKey: true, shiftKey: true }), true)).toBeNull();
    expect(keyAction(key("s", { altKey: true }), true)).toBeNull();
  });

  it("only repeats what is meant to be held down", () => {
    for (const k of ["ArrowRight", "Delete", "+", "-"])
      expect(keyAction(key(k, { repeat: true }), true)).not.toBeNull();
    for (const k of ["a", "z", "s", "?", "0"]) expect(keyAction(key(k, { repeat: true }), true)).toBeNull();
  });

  it("deletes, copies and opens a menu only when something is picked", () => {
    expect(keyAction(key("Delete"), false)).toBeNull();
    expect(keyAction(key("d", { ctrlKey: true }), false)).toBeNull();
    expect(keyAction(key("F10", { shiftKey: true }), false)).toBeNull();
    expect(keyAction(key("F10", { shiftKey: true }), true)).toBe("menu");
    expect(keyAction(key("ContextMenu"), true)).toBe("menu");
  });
});

describe("resolveKeyAction", () => {
  it("does nothing while you type, except go to the ask box", () => {
    const typing = { ...ctx, target: target({ tagName: "INPUT" }) };
    expect(resolveKeyAction(key("s"), typing)).toBeNull();
    expect(resolveKeyAction(key("Delete"), typing)).toBeNull();
    expect(resolveKeyAction(key("k", { ctrlKey: true }), typing)).toBe("ask");
  });
  it("leaves Space to a focused button and the arrows to a focused choice", () => {
    expect(resolveKeyAction(key(" "), { ...ctx, target: target({ tagName: "BUTTON" }) })).toBeNull();
    expect(resolveKeyAction(key("ArrowLeft"), { ...ctx, target: target({ role: "radio" }) })).toBeNull();
    expect(resolveKeyAction(key("ArrowLeft"), { ...ctx, target: target({ tagName: "BUTTON" }) })).toBe(
      "back",
    );
  });
  it("is quiet behind a dialog, but ? still closes its own list", () => {
    expect(resolveKeyAction(key("s"), { ...ctx, modalOpen: true })).toBeNull();
    expect(resolveKeyAction(key("?"), { ...ctx, modalOpen: true })).toBeNull();
    expect(resolveKeyAction(key("?"), { ...ctx, modalOpen: true, shortcutsOpen: true })).toBe("overlay");
  });
});

describe("targets", () => {
  it("knows a text box and what presses itself with Space", () => {
    expect(isTypingTarget(target({ tagName: "TEXTAREA" }))).toBe(true);
    expect(isTypingTarget(target({ isContentEditable: true }))).toBe(true);
    expect(isTypingTarget(target({ tagName: "BUTTON" }))).toBe(false);
    expect(ownsSpace(target({ role: "switch" }))).toBe(true);
    expect(ownsSpace(target())).toBe(false);
  });
});
