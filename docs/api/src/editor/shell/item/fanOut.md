# src/editor/shell/item/fanOut.ts

Applies a change made on one of several picked things to all of them.

## fanOut

```ts
export function fanOut(op: EditOp, picks: readonly string[]): EditOp
```

An `update_` or `set_` op on a picked id becomes a `batch` over all picks, so it is one undo step. Times and the row (`layer`) are left out, so the things do not all move onto one another. Other ops pass unchanged.

### Used by

- `item/ItemPage.tsx`.
