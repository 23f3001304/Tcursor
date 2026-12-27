# src/editor/stage/pick/pictureMenu.tsx

The right click menu of the picture.

## pictureMenu

```tsx
export function pictureMenu(p: ShellProps, press: PicturePress, at: MenuPoint): MenuSpec
```

On a thing, its own menu (`clipMenu`). On the camera, its look, layout and movement. Elsewhere, "Zoom in here" aimed at the press, blur or highlight around the press, "Add an effect" (`timeline/menus/effects/addEffect.tsx`, with a box around the press), "Add a graphic", the Add box, and the background and cursor pages. The entries that need a spot on the recording are absent when the press was off it.
