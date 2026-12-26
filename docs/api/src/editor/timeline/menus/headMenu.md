# src/editor/timeline/menus/headMenu.tsx

The right click menu of a track name.

## headMenu

```tsx
export function headMenu(p: ShellProps, id: TrackId, off: ReadonlySet<TrackId>): MenuSpec
```

Mute or hide where the track allows it, then select all and clear for tracks that hold blocks.

### Used by

- `board/Heads.tsx`.
