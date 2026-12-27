# src/shared/looks/look.ts

Questions about one effect that several parts of the editor ask.

## MAX_STILLS

```ts
export const MAX_STILLS = 4;
```

## MAX_PARTS

```ts
export const MAX_PARTS = 7;
```

Both are cut off in Rust too (`edit/look.rs`, `edit/ops/looks.rs`).

## FIRST_STRENGTH

```ts
export const FIRST_STRENGTH = 0.6;
```

## valueOf

```ts
export const valueOf = (set: Look["set"], s: LookSetting): LookValue
```

The own value, or the first one of the catalogue.

## settingsShown

```ts
export function settingsShown(entry: LookEntry, set: Look["set"]): LookSetting[]
```

Leaves out a setting whose `when` does not hold, so no page shows a control that does nothing.

## hasStrength

```ts
export const hasStrength = (k: Look): boolean
```

Not for a `steady` effect, and for one that somebody made only when a formula asks for it.

## titleOf

```ts
export const titleOf = (k: Pick<Look, "look" | "made" | "art">): string
```

An effect that somebody made goes by its own name, a graphic by what it shows, a text by what it is.

## naturalMs

```ts
export const naturalMs = (entry: LookEntry): number
```

## isChanged

```ts
export const isChanged = (k: Look): boolean
```

Whether Reset would do anything. The times, the row and the box do not count. An effect that began with a ready-made one is changed when it is not the same as that any more. A graphic can always go back.

## wholeOf

```ts
export const wholeOf = (looks: readonly Look[], key: string): Look[]
```

The effects of this name that are on for the whole video.

## wholeIn

```ts
export const wholeIn = (looks: readonly Look[], place: LookPlace): Look[]
```

Everything of one place that is on for the whole video.

## Cover

```ts
export interface Cover { by: Look; full: boolean }
```

## coverOf

```ts
export function coverOf(k: Look, looks: readonly Look[]): Cover | null
```

Effects run together, but a change-over replaces the whole picture, so only one of those shows: the higher row wins, then the later start. This finds the one that hides `k` for the longest time. `full` is true when nothing of `k` is left to see. For every other effect it is `null`.

### Behaviours

`look.test.ts`.
