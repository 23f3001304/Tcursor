# src/editor/ask/useAsk.ts

Decides who answers a request: plain editing code where the words are clear, the AI for the rest.

## AskIo

```ts
export interface AskIo {
  docRef: RefObject<EditDoc | null>; dur: number; picks: readonly string[];
  edits: Edits; auto: Auto; plan: Plan;
  writeCaptions: () => void; say: (text: string) => void;
}
```

What `useAsk` needs from the editor.

## useAsk

```ts
export function useAsk(io: AskIo): (text: string) => void
```

Returns a callback that never changes identity and reads the latest `io` through a ref. Nothing happens without words, without a document, or while the AI is busy. In order:

1. `changeWords`, a small change to what is picked. It drops any old suggestions and applies at once.
2. `lookSaid`, an effect or a mix by its name. It is added at the playhead.
3. `wholeWords`, a job on the whole video: tidy, zoom on clicks, cut the quiet parts, write captions.
4. Anything else goes to `plan.ask`.

### Used by

- `src/editor/hooks/edits/useEditing.ts`.
