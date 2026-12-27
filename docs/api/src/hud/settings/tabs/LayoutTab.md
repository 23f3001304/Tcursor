# src/hud/settings/tabs/LayoutTab.tsx

The five layouts: where the screen and the camera sit.

## LayoutTab

```ts
export function LayoutTab({ settings, set, paper }: TabProps & { paper: string }): JSX.Element
```

The preview on top shows the chosen layout with a drawn screen and the values below it, so every slider can be seen working. Only the values a layout uses are shown (`MODE_SLIDERS`, `MODE_HAS_SHAPE`, `MODE_HAS_CORNER`). Reset puts one layout back and leaves the other four.
