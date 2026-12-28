# src/hud/pages/takes.ts

How a recording is named on the Recordings page.

## takenAt

```ts
export const takenAt: (t: RecentProject) => number
```

When it was recorded. A folder TCursor named itself (`rec-` or `film-` and the time) says so; any other falls back to when it was last opened.

## friendlyDate

```ts
export function friendlyDate(ms: number, now?: number, locale?: string): string
```

"Today, 19:38", "Yesterday, 17:41", then the weekday and date, and the year once it is another year. Times follow the computer's own format.

## lengthOf

```ts
export function lengthOf(ms: number | null | undefined): string
```

`6:52`, or `1:02:03` from an hour on, or nothing when the length is not known.

## wordsOf

```ts
export function wordsOf(t: RecentProject, now?: number, locale?: string): { title: string; note: string }
```

The two lines of a row. A recording nobody named is titled by its date; one with a name keeps it and has the date under it. A film without a recording is called Film, with the date under it.
