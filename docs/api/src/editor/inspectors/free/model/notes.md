# src/editor/inspectors/free/model/notes.ts

What a closed fold says is in use inside.

## inUse

```ts
export function inUse(names: readonly (string | false | null | undefined)[]): string
```

The names, or how many when there are more than fit.

## surfaceNote

```ts
export const surfaceNote = ({ ink }: WholeWords): string
```

## behindNote

```ts
export const behindNote = ({ back, behind }: WholeWords): string
```

Under a flat ground nothing else of the picture shows, so only the ground is named.

## echoNote

```ts
export const echoNote = ({ echo, trail }: WholeWords): string
```

## accentNote

```ts
export const accentNote = ({ accent }: WholeWords): string
```

## colourNote

```ts
export const colourNote = ({ ink }: WholeWords): string
```

## formulaNote

```ts
export const formulaNote = (w: WholeWords, slots: readonly Slot[]): string
```

### Behaviours

- `says on a closed fold what is in use inside`
