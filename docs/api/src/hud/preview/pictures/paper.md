# src/hud/preview/pictures/paper.ts

The default wallpaper as a picture for the preview, and the light it throws behind the glass.

## gradientPicture

```ts
export function gradientPicture(stops: Rgb[], deg: number): string
```

A gradient as an SVG data URL. Safe inside a quoted CSS `url()`.

## PLAIN

```ts
export const PLAIN: string
```

The wallpaper called Classic, which has no picture file: slate to plum.

## LIGHT

```ts
export const LIGHT: string
```

A cool blue light, used behind the glass when the wallpaper is `PLAIN`.

## lightOf

```ts
export const lightOf: (paper: string) => string
```

The picture to blur behind the glass: the wallpaper itself, or `LIGHT` for `PLAIN`, whose plum would tint the whole card purple.

## drawnPaper

```ts
export function drawnPaper(bg: BackgroundSettings): string | null
```

The wallpapers that can be drawn here: a colour, a gradient, Classic. `null` for one that needs its thumbnail from the app.

## usePaper

```ts
export function usePaper(bg: BackgroundSettings | undefined): string
```

The wallpaper's picture, or an empty string before the first launch has one. The thumbnails are only 96 pixels wide,
so one is redrawn larger and softened first; stretched as it is, its pixels show as steps. The last picture is kept in
`localStorage` (`tcursor.hud.paper`), so the card opens with its light already there.

### Used by

- `src/hud/Hud.tsx`.
