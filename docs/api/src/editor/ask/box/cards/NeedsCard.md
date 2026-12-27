# src/editor/ask/box/cards/NeedsCard.tsx

What has to happen before the AI can start on a request.

## nameOf

The name of a recording, from its folder.

## askOwn

The words for the user's own Claude: which recording to open, and what they asked for.

## NeedsCard

```tsx
export function NeedsCard({ plan, folder, openAi }): JSX.Element
```

- `agree`: says what is sent and to whom, before anything is. "Agree and start" goes on with the request, so it does not have to be typed again.
- `key`: leads to the settings.
- `own`: the text to give to their Claude.

### Used by

- `src/editor/ask/box/AskBox.tsx`.
