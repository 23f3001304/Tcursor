# src/editor/model/strength.ts

The range and scale of the blur, pixelate and dim strengths.

## STRENGTH_RANGE

```ts
export const STRENGTH_RANGE = [0.004, 0.12]
```

The weakest and strongest blur or pixel size the controls offer.

## DIM_RANGE

```ts
export const DIM_RANGE = [0.2, 0.9]
```

## DEFAULT_STRENGTH

```ts
export const DEFAULT_STRENGTH = { blur: 0.02, pixelate: 0.018 }
```

## hides

```ts
export const hides: (kind: EffectKind) => kind is "blur" | "pixelate"
```

True for the two kinds that cover content and so have a strength.

## strengthShare

```ts
export function strengthShare(v: number): number
```

A strength as 0 to 100 on a logarithmic scale, so equal slider steps look like equal changes.

## strengthOf

```ts
export const strengthOf: (share: number) => number
```

The strength for 0 to 100, rounded to three decimals.
