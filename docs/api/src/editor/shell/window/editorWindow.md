# src/editor/shell/window/editorWindow.ts

Places and resizes the app window while the editor is open. The arithmetic is in `windowPlace.ts`.

## openEditorWindow

```ts
export async function openEditorWindow(): Promise<void>
```

Makes the window resizable and not always on top, sets the smallest size, and puts it where it was last time. The first time it fills the screen's work area.

## toggleFull

```ts
export async function toggleFull(): Promise<void>
```

The middle window button. It sets position and size itself to the work area or back.

## watchWindow

```ts
export function watchWindow(onFull: (full: boolean) => void): () => void
```

After the window has been still for 300 ms, stores its place and reports whether it fills the screen. A minimised window is ignored. Returns the function that stops watching.

### Used by

- `App.tsx` and `top/WindowButtons.tsx`.
