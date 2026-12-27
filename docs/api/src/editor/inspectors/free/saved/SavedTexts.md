# src/editor/inspectors/free/saved/SavedTexts.tsx

The saved looks above the ready-made ones, and the button that saves.

## Saved

```tsx
export interface Saved {
  all: readonly TextLook[];
  write: (change: (s: Settings) => Settings) => void;
}
```

## SavedTexts

```tsx
export function SavedTexts({
  saved,
  has,
  onUse,
}: {
  saved: Saved;
  has: (t: TextLook) => boolean;
  onUse: (words: WordsChange) => void;
}): JSX.Element
```

Nothing at all while none is saved. Each has a menu to rename and delete it.

## SaveText

```tsx
export function SaveText({ w, first, saved }: { w: WholeWords; first: looks.Keep; saved: Saved }): JSX.Element
```

Asks for the name in place, and whether the look, the motion or both are meant.

### Behaviours

- `is kept under a name, used again and taken out`
