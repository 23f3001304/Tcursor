# src/editor/timeline/paint/film.ts

Draws the film track.

## FilmLook

```ts
export interface FilmLook {
  clips: Live[]; trims: Live[]; picks: ReadonlySet<string>;
  carried: { id: string; dx: number; over: string | null } | null;
}
```

`carried` is a clip being reordered.

## drawFilm

```ts
export function drawFilm(p: Paint, reel: Reel, look: FilmLook): void
```

Thumbnails across the whole film, or across each clip with its number, then the trimmed parts over them with their handles.

Scenes are drawn with `sceneTile`.

## drawCarried

```ts
export function drawCarried(p: Paint, reel: Reel, look: FilmLook): void
```

The lifted copy of the carried clip, drawn last so it is on top.

## drawClicks

```ts
export function drawClicks(p: Paint, clicks: readonly number[]): void
```

A dot under the film for each click, only when zoomed in enough.
