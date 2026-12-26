# src/editor/inspectors/spotlight/SpotlightTuning.tsx

## SpotlightTuning

```tsx
export function SpotlightTuning({ effect, look, fx, room, upd, onFx, hasWebcam }): JSX.Element
```

The Fine-tune of a spotlight, in two parts.

For this one: the soft edge, the fades, Start and End, and two buttons that show only while it looks different from the project's:

- **Use the usual settings** clears the spotlight's own values, so it follows the project again.
- **Save as the usual settings** makes this look the project's. Every spotlight without its own values changes with it.

Under **Every spotlight**, what exists only for the project: the glow colour (only for the two looks that have one) and Dim the camera (only with a camera). Without either there is no such heading. A spotlight for the whole video is switched on in one place, the Effects page.
