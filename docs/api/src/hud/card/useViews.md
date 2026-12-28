# src/hud/card/useViews.ts

Where the user is: which page of the card, or which list of the Sources sheet.

## Page

```ts
export type Page = "home" | "screens" | "recordings" | "settings" | "demo"
```

The pages of the idle card.

## SourceView

```ts
export type SourceView = "rows" | "screen" | "camera" | "mic"
```

What the Sources sheet shows during a take: the three rows, or the list of one of them.

## sheetSize

```ts
export const sheetSize: (view: SourceView | null) => SheetSize
```

The sheet's size name for `hudSize`: shut, the rows, or a list. All lists share one height.

## useViews

```ts
export function useViews(recording: boolean): {
  page: Page; setPage: (page: Page) => void;
  sources: SourceView | null; setSources: (view: SourceView | null) => void;
}
```

- When a take ends, both go back to the start, so the card never returns on an old page.
- Escape goes back one step: a page to the first screen, a list to the rows, the rows to a closed sheet. A press
  that something smaller already used (`defaultPrevented`: an open menu, a shortcut being typed) is left alone.

### Used by

- `src/hud/Hud.tsx`.
