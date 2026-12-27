# src/editor/ask/words/lookWords.ts

Effects by name in the ask field, without the AI.

## lookSaid

```ts
export function lookSaid(said: string): Thing | null
```

"add confetti", "show the page turn effect" or only "tilt". The whole request must be the name of an effect, a ready-made one included, of a ready text, a mix or a graphic, with nothing else but words like "add", "the", "here" and "please". Anything more ("add confetti when I press save") is `null` and goes to the AI.

### Behaviours

`lookWords.test.ts`.

### Used by

- `src/editor/ask/useAsk.ts`.
