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

## Group

```ts
export interface Group { key: string; name: string }
```

A heading.

## MOTION_GROUPS

```ts
export const MOTION_GROUPS: readonly Group[]
```

The headings of the motions, in order.

## TEXT_GROUPS

```ts
export const TEXT_GROUPS: readonly Group[]
```

The headings of the ready texts: those of the motions, then Material, Light and shadow, Letters apart, Moving letters, Layout, Interface and Talking to the screen. The written effects on words use them too.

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
