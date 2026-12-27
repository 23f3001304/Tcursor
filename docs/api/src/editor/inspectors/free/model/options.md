# src/editor/inspectors/free/model/options.ts

The choices of the page in plain words.

## Option

```ts
export interface Option<T extends string> {
  value: T;
  label: string;
  title?: string;
}
```

## FONTS

```ts
export const FONTS
```

## CASES

```ts
export const CASES: Option<Case>[]
```

## SIDES

```ts
export const SIDES
```

## SHOWS

```ts
export const SHOWS: Option<Show>[]
```

## PATHS

```ts
export const PATHS
```

## HOLDS

```ts
export const HOLDS: Option<Hold>[]
```

## OVERS

```ts
export const OVERS
```

## PLATES

```ts
export const PLATES
```

## KINDS

```ts
export const KINDS
```

The finishes. The one that lets letters shine is a halo, because Glow is the slider of the look.

## WHENS

```ts
export const WHENS
```

## BYS

```ts
export const BYS
```

## ORDERS

```ts
export const ORDERS
```

## EASES

```ts
export const EASES
```

## SHAPES

```ts
export const SHAPES
```

## AROUNDS

```ts
export const AROUNDS
```

## WHATS

```ts
export const WHATS
```

## MARKS

```ts
export const MARKS
```

The shapes that go with the words.

## whoOptions

```ts
export function whoOptions(who: Who): { value: string; options: Option<string>[] }
```

Which letters move. A list of single words, by their number or by what they say, which only the assistant sets, gets a line of its own so it is not lost.

## whoOf

```ts
export const whoOf = (value: string, now: Who): Who
```

## labelIn

```ts
export const labelIn = <T extends string>(all: readonly Option<T>[], value: T): string
```
