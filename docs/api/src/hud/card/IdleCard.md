# src/hud/card/IdleCard.tsx

The idle card: the head, the page under it, and the note that can sit over both.

## IdleCard

```ts
export function IdleCard({ page, onPage, note, onDismiss, onMinimize, onClose, children }: {
  page: Page; onPage: (page: Page) => void; note: Said | null; onDismiss: () => void;
  onMinimize: () => void; onClose: () => void; children: ReactNode;
}): JSX.Element
```

- `children` is the body of `page`; the card only titles it and slides it. Pages come in from the right and the
  first screen comes back from the left, 28px, on the shared `SOFT` spring.
- Every page but the first adds `deep` to the card: a denser glass, because those pages are mostly small text.

### Used by

- `src/hud/Hud.tsx` - `StateSwap`'s `idle` child.
