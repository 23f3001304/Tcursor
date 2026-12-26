# src/editor/panels/sound/SoundPanel.tsx

The Sound page.

## SoundPanel

```tsx
export function SoundPanel({ settings, mic, system, onChange }): JSX.Element
```

One volume slider (0 to 150%) per sound the recording has. Under Fine-tune, open by default, the voice timing shift and "Reset sound". With no sound at all, only a sentence that says what to do before the next take.

### Behaviours

- `offers only the sounds the recording has`
- `says so when there is no sound at all, and offers nothing to turn`
- `shows the voice timing without a click, because the page has the room`
