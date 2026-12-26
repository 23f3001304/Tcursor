# src/editor/timeline/menus/withPicks.ts

Gives the props as they will be once a pick has been applied.

## withPicks

```ts
export function withPicks(p: ShellProps, picks: string[]): ShellProps
```

A right click picks and opens a menu in the same moment, before React has rendered the new pick.

### Used by

- `menuAt.ts`, `src/editor/stage/pick/pictureMenu.tsx`.
