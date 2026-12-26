# src/editor/ask/box/askError.ts

Turns an AI failure into words for the person.

## askError

```ts
export function askError({ kind, message }: AiError): [title: string, more: string]
```

`offline` (Ollama is not running) and `no_model` (no model installed) get their own advice, and both say that short requests such as "closer" still work without the AI. Any other failure shows the raw message under "That did not work".

### Used by

- `src/editor/ask/box/AskBox.tsx`.
