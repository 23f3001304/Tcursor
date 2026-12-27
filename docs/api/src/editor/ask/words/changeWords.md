# src/editor/ask/words/changeWords.ts

Understands short requests about the picked things, such as "closer" or "make every zoom calmer", without the AI.

## WordChange

```ts
export interface WordChange { op: EditOp; did: string }
```

The edit, and the sentence that says what was done.

## readWords

```ts
export function readWords(query: string): { verbs: Set<Verb>; all: boolean; times: number | null } | null
```

Reads verbs, "all/every/each" and an amount like `1.5x`. Any word it does not know makes it return `null`. This is deliberate: a half understood request must go to the AI, not be applied wrongly.

## changeWords

```ts
export function changeWords(
  query: string, doc: EditDoc, picks: readonly string[], q: { dur: number; dim: number },
): WordChange | null
```

Returns `null` unless all picked things are of one kind.

- "say ..." or "change it to ..." rewrites one text, old or free, one caption, or the words of an effect.
- "say ..." on a graphic goes to its first line, or to the number it counts to when there is a number in it (`lookWords.ts`). "Bigger" sizes all of it.
- "all" or "every" widens to everything of the same kind and name.
- "remove" works only on its own.
- "longer" and "shorter" move the end by 1 second, never into a neighbour. "whole" stretches one of the older effects over the video, on a free row if needed, and turns on an effect of the catalogue for the whole video.
- On a zoom, "calmer", "smooth" and "snappier" change the movement and "cursor" makes it follow. On other things "more" and "less" step the same value as the Quick bar.
- An amount sets a zoom's scale (clamped) or a speed (the nearest preset).

### Behaviours

`words.test.ts`: moves the main value of what is picked; slow and fast mean movement on a zoom; reaches every one of the same kind; makes room for something that lasts the whole video; never runs into a neighbour; rewrites one text or caption; leaves anything not fully understood to the AI.
