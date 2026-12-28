# src/editor/inspectors/time/SceneInspector.tsx

The page of a picked scene.

## USUAL_LONGEST_S

```ts
const USUAL_LONGEST_S = 20;
```

The slider reaches this far, or the few seconds most scenes have would share a hair of it. A longer one is pulled on the timeline.

## SceneInspector

```ts
export function SceneInspector({ scene, clips, map, onApply }): JSX.Element
```

Its length, how long the window takes to fade out before it, and its place in the video.
