# src/editor/panels/graphics/yours/AssetShelf.tsx

The shelf Yours of the Graphics page.

## AssetShelf

```tsx
export function AssetShelf({ all, files, over, pics, carry, onAdd }): JSX.Element
```

Adds files, and lists what was added with its picture and what there is in it. Each can be renamed, and removed after a question that says what follows. Without any it says what can be added.

### Behaviours

- `is added to the video as it is, without a style of the page`
- `takes several files, and one that does not work keeps no other out`
- `gets another name, but not one that is taken`
- `is removed only after the consequence was read`
