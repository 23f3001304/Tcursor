# src/hud/window/useHudWindow.ts

Keeps the window around the glass.

## useHudWindow

```ts
export function useHudWindow(height: number): MotionValue<number>
```

- Returns how high the glass is at this moment. `Hud` gives it to the glass as its height, and to `RedGlide`.
- The first size is set at once and the window is centred on the screen. After that it is never centred again: it
  stays where the user put it, and a change of `height` glides (`morph`).
- When the window moves to a screen with another scale, the size is set again.

### Used by

- `src/hud/Hud.tsx`.
