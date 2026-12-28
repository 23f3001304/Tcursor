# src/shared/art/types.ts

A drawing as the engine keeps it (`src-tauri/src/edit/art`), and a change to one. Only what is not as usual is there.

## Ease

```ts
export type Ease = string
```

The name of the shape of a movement.

## Num

```ts
export type Num = number | string | [at: When, to: number, ease?: Ease][];
```

A number of a part: one that stands still, a formula, or keys (a time, the value there, and the shape of the way to it).

## When

```ts
export type When = number | string;
```

Seconds after the drawing begins, or words of the narration with the seconds they came to. The interface only passes it on.

## Fill

```ts
export type Fill = string | { tones: string[]; turn?: number }
```

A colour by its name or as hex, or several that run into each other.

## PartKind

```ts
export type PartKind = "group" | "box" | "oval" | "line" | "path" | "link" | "words" | "icon" | "picture" | "chart" | "stage" | "solid"
```

What a part is.

## Move

```ts
export interface Move {
  how: string;
  at?: When;
  secs?: number;
  ease?: Ease;
  far?: number;
  each?: number;
}
```

How a part comes or goes.

## Row

```ts
export interface Row { name?: string; value: number; more?: number[]; tone?: string; icon?: string; note?: string }
```

One row of a table. `more` has the numbers of the other columns.

## Stuff

```ts
export type Stuff = "matte" | "clay" | "glossy" | "metal" | "glass" | "glow" | "screen"
```

What a thing with depth is made of.

## Look

```ts
export interface Look extends Seen { at: number; secs: number; ease?; size? }
```

One place that the eye goes to: it sets off at second `at` and is there `secs` later. `size` is how much of the stage that fills which it looks at.

## Eye

```ts
export interface Eye extends Seen { focus?; sharp?; far?; views?; drift? }
```

Where a stage is looked at from: `turn` goes around it, `tip` over it, `near` is how strong the perspective is, and x, y, z the point it looks at, or `on` the id of a part. `focus` makes soft what is nearer or further than the part `sharp`. `views` are the places that it goes to, and `drift` is how much it moves by itself.

## Part

```ts
export interface Part { id?: string; kind: PartKind; ... }
```

One part of the drawing with its place, its colours and what it shows. A group has parts of its own, and `many` makes copies of them, one for every row of a table. The parts of a stage are bodies: `deep` is how thick one is, `stuff` its material, and `act` the movement of a 3D file. A part of the kind `graphic` holds a whole drawing in `art`. A stage has its `eye`, its light and maybe a floor. `cut` opens a body, `apart` moves the parts of a group away from each other, `stream` lets copies ride along a line, and `pin` lets a flat part hold on to a spot in a stage.

## Behind

```ts
export interface Behind { tone?; much?; dark?; soft?; back? }
```

What is done to the picture behind the drawing: a flat colour, or darker and softer.

## Art

```ts
export interface Art { say: string; size: [number, number]; parts: Part[]; ... }
```

The whole drawing. `like` names the ready-made one or the asset it began with, `style` the colours and letters it wears, `tones` colours of its own by name, `data` its tables, and `hold` what it lies on.

## PartChange

```ts
export type PartChange = Loose<Omit<Part, "chart" | "art">> & { chart?: ... | null; art?: ArtChange | null; in?: string }
```

What is different about a part. `null` takes a value away, `art` is a change of the drawing in it, and `in` names the group that a new part is put into.

## ArtChange

```ts
export type ArtChange
```

What is different about a drawing. Parts are changed by their id, `null` takes one away, and a list is replaced as a whole. `like` begins a new drawing, and all the rest is laid over it.
