# src/editor/panels/background/Papers.tsx

The background chooser: wallpaper, colour or gradient.

## PAPERS_SHOWN

```ts
export const PAPERS_SHOWN = COLOURS.length
```

How many wallpapers or gradients show before "All". It equals the number of colours, so the three tabs have the same height.

## CLASSIC_CSS

```ts
export const CLASSIC_CSS: string
```

The picture of the "Classic" card, which has no thumbnail.

## kindOf

```ts
export const kindOf: (bg: BackgroundSettings) => "wallpaper" | "colour" | "gradient"
```

The tab for a background. Pictures and videos belong to the wallpaper tab.

## Pic

```tsx
export const Pic: ({ t }: { t: BackgroundThumb }) => JSX.Element
```

A card picture from a thumbnail's PNG.

## wallpaperOptions

```ts
export function wallpaperOptions(thumbs: BackgroundThumb[]): ShelfOption[]
```

"Classic" (the empty mesh id) followed by the mesh wallpapers, with their groups.

## spreadFirst

```ts
export function spreadFirst(options: ShelfOption[], count: number): ShelfOption[]
```

Reorders so the first `count` take one from each group in turn. The short list then shows the variety. All options stay.

## Papers

```tsx
export function Papers({ folder, bg, setBg }): JSX.Element
```

Loads the thumbnails once and shows empty card places while they load. Switching the tab only changes what is shown; the background changes when a card is picked.
