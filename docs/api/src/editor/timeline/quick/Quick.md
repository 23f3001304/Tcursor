# src/editor/timeline/quick/Quick.tsx

The small bar beside the picked block.

## Quick

```tsx
export function Quick({ p, picked }: { p: ShellProps; picked: Picked }): JSX.Element
```

Less and more for the main value, then Duplicate, Delete and All options. Cuts show Bring back. Captions, speed changes, clips and cuts have no Duplicate button. The last clip has no Delete. All options opens `clipMenu` at the playhead. `placeParts` positions it.

### Used by

- `src/editor/timeline/Timeline.tsx`.
