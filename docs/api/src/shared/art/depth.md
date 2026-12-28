# src/shared/art/depth.ts

The types of what has depth: what a body is made of and where the eye stands that looks at it.

## Stuff

```ts
export type Stuff = "matte" | "clay" | "glossy" | "metal" | "glass" | "glow" | "screen" | "paper" | "rubber" | "satin" | "lacquer" | "stone" | "brushed"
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
