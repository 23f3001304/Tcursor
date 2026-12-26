# src/editor/ask/words/wholeWords.ts

Recognises the four requests about the whole video that need no AI.

## WholeJob

```ts
export type WholeJob = "tidy" | "zoomClicks" | "cutQuiet" | "captions"
```

## wholeWords

```ts
export function wholeWords(query: string): WholeJob | null
```

Ignores punctuation, "please" and "can you", then matches the whole sentence. The patterns are strict on purpose: "cut the first pause" names one thing and goes to the AI.

### Behaviours

`words.test.ts`: the plain forms of each job match; requests about one item or one place do not.
