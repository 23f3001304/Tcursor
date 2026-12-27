# src/editor/inspectors/free/parts/ReadyShelf.tsx

Pictures of the ready-made styles, textures or motions.

## ReadyShelf

```tsx
export function ReadyShelf({
  kind,
  label,
  many,
  value,
  ready,
  groupOf,
  none,
  pics,
  onChange,
}: {
  kind: "style" | "texture" | "motion";
  label: string;
  many: string;
  value: string | null;
  ready: readonly (Recipe | TextureRecipe)[];
  groupOf?: (key: string) => string;
  none?: ShelfOption;
  pics: Stills;
  onChange: (key: string) => void;
}): JSX.Element
```

Six at first, all of them under their headings with one press. `none` is the choice without one.
