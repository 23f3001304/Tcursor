# src/editor/timeline/useLineUi.ts

Timeline interface state: snapping and the add popup.

## AddAt

```ts
export interface AddAt extends MenuPoint { up?: boolean; t?: number }
```

Where the add popup opens, and the time to add at (else the playhead).

## useLineUi

```ts
export function useLineUi(): { snap; toggleSnap; adding; openAdd; closeAdd }
```

Snap is remembered in `localStorage` and is on by default.

## LineUi

```ts
export type LineUi = ReturnType<typeof useLineUi>
```
