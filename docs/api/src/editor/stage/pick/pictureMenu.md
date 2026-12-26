# src/editor/stage/pick/pictureMenu.tsx

The right click menu of the picture.

## boxAround

```ts
export function boxAround([x, y]: [number, number]): [number, number, number, number]
```

A box of a fixed size centred on the point, pushed back inside the picture.

## pictureMenu

```tsx
export function pictureMenu(p: ShellProps, press: PicturePress, at: MenuPoint): MenuSpec
```

On a thing, its own menu (`clipMenu`). On the camera, its look, layout and movement. Elsewhere, "Zoom in here" aimed at the press, blur or highlight around the press, the Add box, and the background and cursor pages. The entries that need a spot on the recording are absent when the press was off it.
