# src/editor/model/freeText.ts

What a free text is called and how long it comes in and leaves.

## isFree

```ts
export const isFree = (k: { look: string } | null | undefined): boolean
```

## spoken

```ts
export const spoken = (text: string): string
```

The words without stars. Of a number that counts, only the one it ends at is left.

## firstWords

```ts
export function firstWords(words: Words | undefined): string
```

The first line with something in it, which is the name of its block.

## needs

```ts
export function needs(w: WholeWords): [come: number, go: number]
```

The seconds its entrance and its way out take.

## textRamps

```ts
export function textRamps(k: Look): [number, number]
```

The same in milliseconds in the block it has. The engine makes both quicker when the block is too short.

### Behaviours

- `is its first line, without the signs around the words`
- `is known by its key`
- `lasts until the last step of each end is done`
- `is quicker in a block that is too short`

### Used by

`blocks.ts`, the menus, the page of a picked block and the stage.
