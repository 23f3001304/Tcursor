# src/editor/model/layoutNames.ts

The words the user reads for the layout ids.

## LAYOUT_NAMES

```ts
export const LAYOUT_NAMES: Record<LayoutPresetName, string>
```

The ids are stored in the project; only these names are shown. For example `screen` reads "Corner" and `camera` reads "Side by side".

## layoutName

```ts
export const layoutName: (id: string) => string
```

The name of an id, or "Layout" for one that is not known.
