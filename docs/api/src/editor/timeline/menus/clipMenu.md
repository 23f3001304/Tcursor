# src/editor/timeline/menus/clipMenu.tsx

The right click menu of the picked things.

## zoomsLike

```ts
export function zoomsLike(z: Zoom, all: readonly Zoom[]): EditOp[]
```

Copies scale, easing and ramp times to every other zoom. Target and time are not copied.

## clipMenu

```tsx
export function clipMenu(p: ShellProps, t: number): MenuSpec
```

`t` is where a split would happen. Cuts only offer to be brought back. Kind rows show only when all picks are one kind. Duplicate is hidden when every pick is a `NO_COPY` kind. Delete is hidden for the last clip, and reads "Back to normal speed" for speed changes.

### Used by

- `menuAt.ts`, `quick/Quick.tsx`, `src/editor/stage/pick/pictureMenu.tsx`.
