# src/hud/devices/choices.ts

What the user chose to record with, kept in `localStorage` (`tcursor.hud.choices`) so the next launch starts the same way.

## Choices

```ts
export interface Choices {
  screen: string | null; mic: string | null; cam: string | null;
  camOn: boolean; micOn: boolean; sysOn: boolean; compat: boolean;
}
```

- `screen`, `mic`, `cam` - ids. `null` means the first one there is.
- `camOn`, `micOn`, `sysOn` - the three switches.
- `compat` - compatibility recording, `startRecording`'s `gameMode`.

## FIRST

```ts
export const FIRST: Choices
```

The first launch: camera and microphone on, computer sound and compatibility off.

## readChoices

```ts
export function readChoices(): Choices
```

The kept choices over `FIRST`. A value of the wrong type is skipped, and broken storage gives `FIRST`.

## useChoices

```ts
export function useChoices(): readonly [Choices, (patch: Partial<Choices>) => void]
```

State plus a setter that also saves. A chosen window is not saved: Windows gives its id to another window later, so
the next launch starts on the main screen instead of on a stranger.

### Used by

- `src/hud/devices/useSources.ts`.
