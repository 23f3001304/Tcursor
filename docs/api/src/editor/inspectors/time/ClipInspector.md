# src/editor/inspectors/time/ClipInspector.tsx

## ClipInspector

```tsx
export function ClipInspector({ picked, clips, map, looks, room, onApply }): JSX.Element
```

The page of a clip.

- **Blend in**: how long the clip before fades into this one, up to what the core allows (`blendCeiling`). The clip that opens the video has nothing before it and says so. When an effect changes over to this clip its name is there instead, since the blend would do nothing.
- One line with where the clip plays in the finished video. Clips can be in another order than they were recorded, so this is not the time in the title.

Fine-tune has the clip's place in the order, and the part of the recording it takes (Start, End). With several clips picked only the blend stays, shown for the first one that can have it. Removing a clip is done from the timeline.
