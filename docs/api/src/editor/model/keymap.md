# src/editor/model/keymap.ts

Decides which editor action a keydown means. It is pure, so the modifier, repeat and focus rules are tested without a DOM (`keymap.test.ts`). `useEditorKeymap` is the caller.

## KeyLike

```ts
export interface KeyLike { key: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean; repeat: boolean; shiftKey?: boolean }
```

What is read from a `KeyboardEvent`. A plain interface, so tests pass object literals.

## KeyAction

```ts
export type KeyAction = "play" | "back" | "forward" | "add" | "zoom" | "text" | "ask" | "split"
  | "duplicate" | "all" | "delete" | "menu" | "deselect" | "closer" | "wider" | "whole" | "overlay" | null
```

`null` means the key is not ours.

## TargetLike

```ts
export interface TargetLike { tagName: string; role: string | null; isContentEditable: boolean }
```

The focused element, as far as the rules care.

## isTypingTarget

```ts
export function isTypingTarget(t: TargetLike): boolean
```

True for an input, a textarea or editable content.

## ownsSpace

```ts
export function ownsSpace(t: TargetLike): boolean
```

True when Space already means something on the focused element: buttons, selects, and the switch, checkbox, radio, menu item, tab, combobox and option roles.

## keyAction

```ts
export function keyAction(e: KeyLike, hasSel: boolean): KeyAction
```

| Key | Action |
| --- | --- |
| Space | `play` |
| Left, Right | `back`, `forward` |
| A | `add` |
| Z | `zoom` |
| T | `text` |
| S or B | `split` |
| Delete, Backspace | `delete` |
| Menu key, Shift+F10 | `menu` |
| Escape | `deselect` |
| + or =, - | `closer`, `wider` |
| 0 | `whole` |
| ? | `overlay` |
| Ctrl/Cmd+K, D, A | `ask`, `duplicate`, `all` |

- Alt, and Ctrl with Shift, do nothing.
- `delete`, `duplicate` and `menu` need a selection.
- A held key repeats only `play`, `back`, `forward`, `delete`, `closer` and `wider`.

## resolveKeyAction

```ts
export function resolveKeyAction(e: KeyLike, ctx: { hasSel: boolean; modalOpen: boolean; shortcutsOpen: boolean; target: TargetLike }): KeyAction
```

Applies where the focus is and what is open on top of `keyAction`.

- While typing, only `ask` gets through, and not over a modal.
- A modal blocks everything, except that `overlay` can close the shortcuts sheet.
- `play` yields to an element that owns Space.
- `back` and `forward` yield to radios, tabs, sliders, menu items, comboboxes, options and spin buttons.
