# src/editor/inspectors/text/TextInspector.tsx

The page of an old text: a title, lower third, big number or callout. New ones are free texts (`../free/FreeTextInspector.md`).

## TextInspector

```tsx
export function TextInspector({ item, ids, room, onApply, onFree }): JSX.Element
```

- **Words** and **Second line** (`fields/Words.md`), for a single picked text. The first one has `data-name="Words"`, which is how a double-click on the timeline finds it. An empty second line is stored as none.
- **Style**: four cards, white words on a dark picture as in the video.
- **Appears with**: Fade, Slide, Pop, Type. In the middle of the picture a slide has no edge to come from and the core fades instead. Its tooltip says so.
- The rest is in `TextTuning.md`.
- **Turn into the new text**, for a single one, calls `onFree`.
