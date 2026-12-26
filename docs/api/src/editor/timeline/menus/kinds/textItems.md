# src/editor/timeline/menus/kinds/textItems.tsx

Menu rows for picked titles and other texts.

## textItems

```tsx
export function textItems(p: ShellProps, text: TextItem, hits: Picked["hits"]): MenuItem[]
```

Style, size, entry animation and height. "Edit the words" shows for one text only. Changing the height keeps each text's left or right side and resets its hand offset.
