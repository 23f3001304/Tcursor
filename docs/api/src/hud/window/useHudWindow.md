# src/hud/window/useHudWindow.ts

Keeps the window the size of what is in it.

## useHudWindow

```ts
export function useHudWindow(mode: HudMode, pill: PillParts, sheet: SheetSize): void
```

- The first size is set at once and the window is centred on the screen. After that it is never centred again: it
  stays where the user put it, and a change of size glides (`morphWindow`, 220ms).
- When the window moves to a screen with another scale, the size is set again.
- Every change ends with `keepHidden`.

### Used by

- `src/hud/Hud.tsx`.
