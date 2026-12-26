# src/editor/panels/cursor/ClickFields.tsx

The settings for what happens on a click and while the effect key is held.

## clickStyleOf

```ts
export const clickStyleOf: (c: ClickFxSettings) => ClickFxStyle
```

The style in effect. A switched off setting reads as `none`, whatever style it holds.

## ClickShelf

```tsx
export const ClickShelf: ({ clicks, set }) => JSX.Element
```

The click effects as cards, four before "All". Picking one also switches click effects on.

## ClickTuning

```tsx
export function ClickTuning({ clicks, set }): JSX.Element | null
```

Colour and strength. Nothing when the style is `none`.

## HeldEffect

```tsx
export const HeldEffect: ({ clicks, set }) => JSX.Element
```

Picks the effect used while the effect key is held.
