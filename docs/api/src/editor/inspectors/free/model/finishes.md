# src/editor/inspectors/free/model/finishes.ts

The finishes of the look and those of the movement as one list.

## FinishAt

```ts
export interface FinishAt {
  from: From;
  at: number;
  finish: Finish;
}
```

`from` says where it is kept.

## finishesOf

```ts
export const finishesOf = (w: WholeWords): FinishAt[]
```

## patchFinish

```ts
export const patchFinish = (w: WholeWords, { from, at }: FinishAt, patch: Partial<Finish>): WordsChange
```

## dropFinish

```ts
export const dropFinish = (w: WholeWords, { from, at }: FinishAt): WordsChange
```

## addFinish

```ts
export function addFinish(w: WholeWords, look: Kind): WordsChange | null
```

Into the look, and into the movement once the look is full. `null` when both are.

## kindsLeft

```ts
export const kindsLeft = (w: WholeWords): Option<Kind>[]
```

Those that are not in use.

### Behaviours

- `shows the finishes of the look and of the movement as one list`
- `changes and removes a finish where it is kept`
- `adds to the look, then to the movement, until both are full`
- `says on a closed fold what is in use inside`
