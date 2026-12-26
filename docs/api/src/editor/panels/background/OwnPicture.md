# src/editor/panels/background/OwnPicture.tsx

The last card of the wallpapers: the user's own picture or video.

## OwnPicture

```tsx
export function OwnPicture({ own, on }): JSX.Element
```

`own` comes from `useOwnPicture`. With no file yet, a click chooses one. With a file that is not in use, a click uses it. When it is in use, a click or a right click opens a menu: choose another, or remove it from this video.
