# src/editor/inspectors/caption/CaptionInspector.tsx

The page for a picked caption: its words and times, splitting and joining.

## CaptionInspector

```tsx
export function CaptionInspector({ caption, captions, onAll, ids, room, onApply }): JSX.Element
```

- With one caption: the words, start and end, "Split before a word", "Split at the playhead" (only while the playhead is inside it) and "Join with the next one" (disabled on the last).
- With several (`ids`): only "Delete these captions".
- "Look and all captions" calls `onAll`.

### Behaviours

- `splits before a word and joins with the next one`
- `has nothing to join after the last one, and nowhere to split a single word`
- `leads to the page of every caption`
