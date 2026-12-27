# src/shared/brand/SunriseMark.tsx

The living logo as a React component.

## SunriseMark

```tsx
export function SunriseMark({ size = 96, scene = "idle", done = 1, hops = false }): JSX.Element
```

- `size` is the width of the tile. The canvas is 1.5 times as wide, so the sun can leap out of the tile, and negative margins keep the layout at `size`.
- `scene` and `done` go to `Player.show`.
- `hops` lets the sun jump once when the mark appears.
- Each mount makes its own canvas, because a WebGL context that was let go cannot be used again.
- Without WebGL2 it shows `/brand/tcursor-icon.png`. With reduced motion it draws one still picture for each change.

### Used by

- `src/editor/stage/StageEmpty.tsx` - the opening, while the preview is prepared.
- `src/editor/shell/top/ExportSheet.tsx` - the sun rises with the export and hops when it is done.
