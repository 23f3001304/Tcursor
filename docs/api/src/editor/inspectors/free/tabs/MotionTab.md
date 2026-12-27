# src/editor/inspectors/free/tabs/MotionTab.tsx

The third part of the page: a ready-made motion and what it is made of.

## MotionTab

```tsx
export function MotionTab({
  one,
  len,
  now,
  pics,
  saved,
  ...p
}: FreeProps & { one: boolean; len: number; now: () => number; pics: Stills; saved: Saved }): JSX.Element
```

`len` is the length of the text and `now` the playhead in it, both in seconds. A step that is added opens at once, and one card is open at a time.

### Behaviours

- `takes a ready one, or none`
- `opens a step, changes it and takes it out`
- `is only changed as a whole for more than one text`
