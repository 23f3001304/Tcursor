# src/editor/director/way/CopyText.tsx

A text to take somewhere else, with a Copy button.

## SAID_MS

How long the button says "Copied".

## CopyText

```tsx
export function CopyText({ text, label }: { text: string; label: string }): JSX.Element
```

The text stands in a field that cannot be changed, and a click into it selects all of it. If the clipboard cannot be used, it can still be copied by hand.

### Used by

- `ask/box/cards/NeedsCard.tsx`, `shell/settings/ai/AiSettings.tsx`.
