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

`t` is where a split would happen. Cuts offer to be brought back and to change over with an effect; so do clips near a join (`effects/changeOver.tsx`). Kind rows show only when all picks are one kind. Duplicate is hidden when every pick is a `NO_COPY` kind, or an effect for the whole video. Delete is hidden for the last clip, and reads "Back to normal speed" for speed changes.

### Used by

- `menuAt.ts`, `quick/Quick.tsx`, `src/editor/stage/pick/pictureMenu.tsx`.
