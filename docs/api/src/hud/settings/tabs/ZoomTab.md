# src/hud/settings/tabs/ZoomTab.tsx

How zooms feel by default.

## feelOf

```ts
export function feelOf(z: ZoomSettings): Feel | null
```

Which of Subtle, Balanced and Punchy these numbers are, or `null` once one of them was changed by hand.

## ZoomTab

```ts
export function ZoomTab({ settings, set }: TabProps): JSX.Element
```

The three feels, then the editor's own zoom fields, with the rarer ones under Fine-tune. Reset leaves the camera's own zoom behaviour alone, since that belongs to Layout.
