# src/editor/inspectors/spotlight/SpotlightInspector.tsx

The page of a spotlight.

## SpotlightInspector

```tsx
export function SpotlightInspector({ effect, fx, ids, room, onApply, onFx, hasWebcam }): JSX.Element
```

- **Darkness**, 20 to 90%, and **Circle**, 5 to 30% of the picture. A spotlight that stays on an object has its shape, so it has no circle.
- **Look**: six cards, three of them shown first. The pictures use the project's glow colour.

The controls show what the video shows. A value the spotlight does not set comes from the project (`lookOf`), and moving a control writes the spotlight's own. There are no switches for "override": the way back is one button in Fine-tune (`SpotlightTuning.md`).

- `fx` is the project's `clickfx` settings.
- `onFx` changes them.
