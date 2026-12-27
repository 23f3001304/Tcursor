# src/editor/ask/startAsk.ts

Opens the Ask from anywhere in the editor.

## startAsk

```ts
export const startAsk = (text: string): void
```

Puts the beginning of a sentence into the field, for the person to finish.

## useAskStart

```ts
export function useAskStart(begin: (text: string) => void): void
```

The Ask listens with it.

### Behaviours

- `puts the beginning of a sentence into the Ask, with the caret behind it`
