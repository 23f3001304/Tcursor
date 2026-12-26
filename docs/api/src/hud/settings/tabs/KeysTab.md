# src/hud/settings/tabs/KeysTab.tsx

The keys that work while recording.

## chordFromEvent

```ts
export function chordFromEvent(e: Pressed): string | null
```

A key press as the text Rust reads, like `Ctrl+Alt+Z`, or `null` while only Ctrl, Alt or Shift is down and for keys the recorder cannot listen for. Letters and digits only.

## clashOf

```ts
export function clashOf(keys: HotkeySettings, key: Key): string | null
```

The name of another shortcut that uses the same keys, or `null`.

## KeysTab

```ts
export function KeysTab({ settings, set }: TabProps): JSX.Element
```

Press a shortcut, then the new keys. Escape or leaving it keeps the old one. Two shortcuts on the same keys are allowed but both say so, because only one of them would work.
