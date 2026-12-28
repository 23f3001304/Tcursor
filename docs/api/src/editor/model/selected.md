# src/editor/model/selected.ts

Finds what the picked ids are, and gives the word, the icon and the time span for them.

## SelectedClip

```ts
export type SelectedClip = { kind: "zoom"; zoom: Zoom } | { kind: "fx"; effect: EffectRegion } | { kind: "mask"; effect: EffectRegion } | ...
```

One picked thing with its data. Effects are split into `fx` (spotlight) and `mask` (blur, pixelate, highlight), although the project keeps them in one list. An effect of the catalogue is `look`. An added sound is `sound` or `music`, although both are in one list.

## SelectedKind

```ts
export type SelectedKind = SelectedClip["kind"];
```

## selectedClip

```ts
export function selectedClip(doc: EditDoc, sel: string | null): SelectedClip | null
```

Looks the id up in every list of the project. `null` for no id, or for an id that is gone.

## wordFor

```ts
export function wordFor(hit: SelectedClip): string
```

The name shown for it. A text is named by its kind ("Lower third", "Big number") and a mask by its own ("Blur"), and so is an effect ("Tilt"). A graphic goes by what it shows. An effect that somebody made goes by the name they gave it, a sound by its name in the list, and music by its style.

## lookMark

```ts
export const lookMark = (key: string): Mark
```

The icon of its group, or the one of graphics.

## markFor

```ts
export const markFor: (hit: SelectedClip) => Mark
```

The glyph for it.

## spanFor

```ts
export function spanFor(hit: SelectedClip): [number, number] | null
```

Start and end in ms. A clip gives its range in the recording. A camera move is one instant and an effect for the whole video has no place in time, so they give `null`, and so does music for the whole video.

## Picked

```ts
export interface Picked { hits: SelectedClip[]; first: SelectedClip; same: boolean; label: string; mark: Mark }
```

## nounOf

```ts
export const nounOf = (picked: Picked): string
```

What to call the picked things in the middle of a sentence. A free text is "text" and a graphic "graphic". An effect is "effect", because its own name reads badly there ("Change this word by word").

## pickedOf

```ts
export function pickedOf(doc: EditDoc, picks: readonly string[]): Picked | null
```

Ids that are gone are dropped. `same` means one kind and one word, so a blur and a spotlight are not the same. The label is the word, "3 zooms", "Tilt × 3" for effects, "2 texts" and "2 graphics" for those, or "3 things" for different kinds.

### Behaviours

- `is null for a stale id that matches nothing, so a deleted clip collapses it too`
- `splits the one effects list by kind, so a mask is not a spotlight`
- `names one thing by its own word and several of a kind by count`
