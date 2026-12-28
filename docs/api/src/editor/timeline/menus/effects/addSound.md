# src/editor/timeline/menus/effects/addSound.tsx

"Add a sound" in the menus of the timeline.

## addSound

```ts
export function addSound(p: ShellProps, t: number): MenuRow
```

Six usual ones, all others by their name, and the way to the Sound page. The strongest moment of the sound lands on the place that was clicked.

## sayHere

```tsx
export const sayHere = (p: ShellProps, t: number): MenuRow => …
```

Leads to "Say this" on the page Sound, with the playhead where it was asked for.
