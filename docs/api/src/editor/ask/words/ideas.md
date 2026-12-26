# src/editor/ask/words/ideas.ts

Suggested requests for the ask field before anything is typed.

## ideasFor

```ts
export function ideasFor(picked: Picked | null, has: { quiet: boolean; captions: boolean }): string[]
```

When the picked things are one kind, the ideas fit that kind ("Closer" for a zoom, "Stronger" for a blur). Otherwise they are whole video jobs. "Cut the quiet parts" shows only when there are some, "Write captions" only when there are none yet. The wording is what `changeWords` and `wholeWords` understand, so change them together.

### Used by

- `src/editor/ask/box/rows.tsx`.
