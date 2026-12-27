# src/editor/director/way/aiWay.ts

The state of the AI, kept once for the whole editor. The settings and the Ask box read the same one, so a key that is added in the settings counts in the Ask box at once.

## Need

What is missing before a request can go out: a key, the user's yes, or, for their own Claude, that they give it the request themselves.

## aiStatus

The state, loaded if nobody has done so yet.

## loadAi

Loads it again.

## chooseAi

Changes the choice and keeps the answer.

## setAiKey

Stores or removes the key.

## useAiStatus

```ts
export function useAiStatus(): AiStatus | null
```

The state for a component. `null` until it is loaded.

## needOf

```ts
export function needOf(s: AiStatus): Need | null
```

What stands between a request and an answer. The key comes first, then the yes. The AI on this computer needs neither.

## wayName

The AI in a few words, for the foot of the list of ideas.
