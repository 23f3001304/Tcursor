# src/editor/timeline/board/Bars.tsx

The two scroll bars of the timeline. `placeParts` sizes and places them.

## SideBar

```tsx
export function SideBar({ line, parts }: { line: Engine | null; parts: RefObject<Parts> }): JSX.Element
```

Drag the thumb to scroll in time. A press beside the thumb first centres the view there.

## UpDownBar

```tsx
export function UpDownBar({ line, parts }: { line: Engine | null; parts: RefObject<Parts> }): JSX.Element
```

Scrolls the tracks up and down.

### Used by

- `src/editor/timeline/Timeline.tsx`.
