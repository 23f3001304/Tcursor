# src/shared/brand/TcursorMark.tsx

The TCursor mark as an inline SVG: a wave and a dot, without the tile of the app icon. No screen imports it at present.

## TcursorMark

```tsx
export function TcursorMark({ size = 20, dotColor = "var(--e-primary, #ef4444)", state = "idle", pct }): JSX.Element
```

- `size` sets width and height. The drawing is wider than tall and fits inside without stretching.
- The wave uses `currentColor` in every state. Only the dot changes colour, for `directing`.
- `state` moves the wave (`flowSeconds`), pulses the dot (`dotPulses`) and tints it (`dotTint`). `pct` sets the speed while exporting.
- Moving wave: five copies of the path one period apart, so no gap shows during the loop. Idle draws one still path.
- Under reduced motion nothing moves.

It reads no settings; the caller decides which `state` to pass.
