# src/editor/ask/words/ideas.ts

Suggested requests for the ask field before anything is typed.

## ideasFor

```ts
export function ideasFor(
  picked: Picked | null,
  has: { quiet: boolean; captions: boolean; asset?: string },
): string[]
```

When the picked things are one kind, the ideas fit that kind ("Closer" for a zoom, "Stronger" for a blur or an effect, "Make it melt like ice" for a free text). Otherwise they are whole video jobs. The first three ("Make a launch video", "Make a tutorial", "Make a short upright clip") go to the AI; the director knows them from its `recipes.md`. So do the ideas for graphics: a diagram, three facts with large numbers, and one with the newest thing the user brought (`asset`), if there is any. The others work without one. "Cut the quiet parts" shows only when there are some, "Write captions" only when there are none yet. The wording of those others is what `changeWords` and `wholeWords` understand, so change them together.

### Used by

- `src/editor/ask/box/rows.tsx`.
