# src/hud/preview/Frame.tsx

A small 16:9 picture of the finished video: wallpaper, the screen with its corners and shadow, the camera where it will sit.

## BlankScreen

```ts
export const BlankScreen: () => JSX.Element
```

A drawn desktop with two windows, for a screen whose picture is not there yet or cannot be taken.

## Frame

```ts
export function Frame({ mode, ma, paper, live, cam }: {
  mode: ModeKey; ma: ModeAppearance; paper: string; live?: Live; cam: ReactNode;
}): JSX.Element
```

- Everything is placed by `sceneOf` from the settings themselves, so changing a size or a corner in Settings changes
  this picture the way it will change the video.
- `live` - the canvas with the live picture (`pictures/useLive.md`). It lies over `BlankScreen` and fades in with its first
  picture. The shape of the picture decides the shape of the screen. Without it, `BlankScreen` stays.
- `cam` - what fills the camera's place: the live video, or a figure in Settings. Anything falsy leaves it out.

### Used by

- `src/hud/home/HomePage.tsx`, `src/hud/settings/tabs/LayoutTab.tsx`.
