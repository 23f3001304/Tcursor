# src/editor/model/selected.ts

Finds what the picked ids are, and gives the word, the icon and the time span for them.

## SelectedClip

```ts
export type SelectedClip = { kind: "zoom"; zoom: Zoom } | { kind: "fx"; effect: EffectRegion } | { kind: "mask"; effect: EffectRegion } | ...
```

One picked thing with its data. Effects are split into `fx` (spotlight) and `mask` (blur, pixelate, highlight), although the project keeps them in one list.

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

The name shown for it. A text is named by its kind ("Lower third", "Big number") and a mask by its own ("Blur").

## markFor

```ts
export const markFor: (hit: SelectedClip) => Mark
```

The glyph for it.

## spanFor

```ts
export function spanFor(hit: SelectedClip): [number, number] | null
```

Start and end in ms. A clip gives its range in the recording. A camera move is one instant, so it gives `null`.

## Picked

```ts
export interface Picked { hits: SelectedClip[]; first: SelectedClip; same: boolean; label: string; mark: Mark }
```

## pickedOf

```ts
export function pickedOf(doc: EditDoc, picks: readonly string[]): Picked | null
```

Ids that are gone are dropped. `same` means one kind and one word, so a blur and a spotlight are not the same. The label is the word, "3 zooms", or "3 things" for a mix.

### Behaviours

- `is null for a stale id that matches nothing, so a deleted clip collapses it too`
- `splits the one effects list by kind, so a mask is not a spotlight`
- `names one thing by its own word and several of a kind by count`
