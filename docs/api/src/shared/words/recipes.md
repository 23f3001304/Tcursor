# src/shared/words/recipes.ts

The ready-made texts, styles, textures and motions. They are read from the files the engine uses, so both always know the same.

## Recipe

```ts
export interface Recipe {
  key: string;
  name: string;
  say: string;
  words: WordsChange;
}
```

`say` is the sentence that is shown and searched.

## TextureRecipe

```ts
export interface TextureRecipe extends Omit<Recipe, "words"> {
  words: { tones?: Hex[]; stuff: Partial<Stuff> };
}
```

A texture brings its surface and the colours that go with it.

## MotionRecipe

```ts
export interface MotionRecipe extends Recipe {
  group: string;
  secs: number;
}
```

`secs` is the length it was made for.

## MOTION_GROUPS

```ts
export const MOTION_GROUPS: readonly { key: string; name: string }[]
```

The headings of the motions and of the ready texts, in order.

## STYLES

```ts
export const STYLES
```

## TEXTURES

```ts
export const TEXTURES
```

## MOTIONS

```ts
export const MOTIONS
```

## TEXTS

```ts
export const TEXTS
```

## textStill

```ts
export const textStill = (kind: "text" | "style" | "texture" | "motion", key: string): string
```

The name under which `look_stills` draws a picture of one.

## textOf

```ts
export const textOf = (key: string): MotionRecipe | undefined
```

## FIRST_TEXT

```ts
export const FIRST_TEXT: MotionRecipe
```

The one a new text starts as.
