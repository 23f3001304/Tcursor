# src/editor/panels/layout/LayoutPanel.tsx

The Layout page: the layout at the playhead, its sizes and saved looks.

## LayoutPanel

```tsx
export function LayoutPanel({ doc, presets, hasWebcam, edits, line, dur, applyOp, pick, onSaveSettings }): JSX.Element
```

- A card changes the layout part under the playhead. With no part there, it places a new one, except for "Corner" (`screen`), which is what an empty stretch already shows.
- "By hand" picks the part so it can be arranged on the picture.
- The sliders change every part of that layout, because sizes are a setting of the project, not of one part.
- Without a webcam there are no layout cards and no camera size.

### Behaviours

- `lights the layout at the playhead`
- `changes the part at the playhead, and picks it only to arrange it by hand`
- `fills the empty part at the playhead, unless it already looks like that`
- `shows only the sizes the layout has`
- `shows only the screen sizes without a webcam`
