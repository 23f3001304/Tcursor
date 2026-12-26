# src/editor/panels/background/useOwnPicture.ts

Choosing, using and removing the user's own background file.

## useOwnPicture

```ts
export function useOwnPicture(folder: string, bg: BackgroundSettings, setBg): { asset, busy, error, picture, choose, show, remove }
```

- `choose` opens the file dialog and imports the file into the project.
- `show` uses the stored file again.
- `remove` deletes it. When it was the background, the background goes back to the Classic wallpaper.
- `picture` is the thumbnail URL, or `""`.

### Used by

- `Papers.tsx` and `OwnPicture.tsx`.
