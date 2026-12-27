# src/editor/inspectors/text/fields/Words.tsx

## Words

```tsx
export function Words({ name, value, rows = 1, placeholder, max, onChange }: {
  name: string;
  value: string;
  rows?: number;
  placeholder?: string;
  max?: number;
  onChange: (text: string) => Promise<unknown>;
}): JSX.Element
```

A box to type a text in. It keeps a draft while it has focus, so the answer to an earlier keystroke can never replace what is being typed. The draft is sent 160 ms after the last key, on leaving the box, and when the page goes away. Keys stop here, so Space and Delete do not reach the timeline. `max` is the most letters it takes.

The caller gives it a `key` with the text's id, so picking another text starts a new box instead of moving a draft to it.
