# src/editor/inspectors/free/parts/props.ts

What every part of the page gets.

## FreeProps

```ts
export interface FreeProps {
  w: WholeWords;
  words: Words;
  send: (change: WordsChange) => Promise<unknown>;
}
```

`w` has every value, `words` only what the project keeps, `send` makes one change.
