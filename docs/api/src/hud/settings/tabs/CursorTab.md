# src/hud/settings/tabs/CursorTab.tsx

The cursor, what a click looks like, and the spotlight.

## CursorTab

```ts
export function CursorTab({ settings, set, paper }: TabProps & { paper: string }): JSX.Element
```

The cursor and click parts are the editor's `CursorPanel`. The spotlight has its look, a switch to keep it on from start to end, and its glow, darkness, circle and edge under Fine-tune.
