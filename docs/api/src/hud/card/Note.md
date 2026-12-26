# src/hud/card/Note.tsx

Something to tell the user, said in full: what went wrong, or that a cut off recording was saved. It lies over the top of the card on its own glass, so a long message is never cut to a few letters.

## Said

```ts
export interface Said { text: string; onOpen?: () => void }
```

With `onOpen` it is good news: a film icon instead of the warning, and an Open button.

## Note

```ts
export function Note({ said, onClose }: { said: Said | null; onClose: () => void }): JSX.Element
```

`null` shows nothing. The text wraps, can be selected, and scrolls past 120px. `role="alert"` reads it out.

### Used by

- `src/hud/card/IdleCard.tsx`.
