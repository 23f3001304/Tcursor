# src/editor/panels/cursor/TryCursor.tsx

A small area where the cursor settings can be tried with the mouse.

## TryCursor

```tsx
export function TryCursor({ cursor, clicks, sprite, wallpaper }): JSX.Element
```

The drawn cursor follows the mouse with a spring that gets looser as smoothness rises. A press shows the click effect and the bounce. Leaving the area sends the cursor back to its resting place. Smoothing, size, bounce and the pack picture apply only in the `enhanced` style; `hidden` draws no cursor. Under reduced motion it jumps.

It is an impression of the feel, not the export's cursor path.
