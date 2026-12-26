# src/hud/preview/scene.ts

Where the screen and the camera sit in a 1920 by 1080 frame. The same sums as `resolve` in `src-tauri/src/export/scene/mod.rs`, so the preview matches the export; change both together.

## Panel

```ts
export interface Panel { x: number; y: number; w: number; h: number; radius: number }
```

A rounded box, in frame pixels.

## Scene

```ts
export interface Scene { screen: Panel | null; cam: Panel | null }
```

Both boxes. `null` means the layout does not show it.

## sceneOf

```ts
export function sceneOf(mode: ModeKey, ma: ModeAppearance, aspect: number): Scene
```

The scene of one layout. `aspect` is the recorded screen's width over its height.

## placed

```ts
export const placed: (p: Panel) => { left: string; top: string; width: string; height: string; borderRadius: string }
```

A panel as CSS, in shares of the frame, so it is right at any size. The radius is in `cqh`, a share of the frame's height.
