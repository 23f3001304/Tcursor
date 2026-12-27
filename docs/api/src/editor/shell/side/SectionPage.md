# src/editor/shell/side/SectionPage.tsx

Chooses the panel for the open section and hands it what it needs.

## SectionPage

```tsx
export function SectionPage({ p, section, wallpaper }): JSX.Element
```

Settings changes are saved with `saveDocSettings`. The Cursor and the Background page get a row for effects that belong with them (`panels/effects/pages/LookRows.tsx`). It also imports the pages' stylesheet.
