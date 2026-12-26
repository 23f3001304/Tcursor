# src/editor/panels/camera/CameraTuning.tsx

The camera bubble's shape, gaps, ring and shrinking.

## CameraRing

```tsx
export function CameraRing({ ma, set }): JSX.Element
```

The ring switch, and its width and colour while it is on. Switching it off stores `null`.

## CameraTuning

```tsx
export function CameraTuning({ mode, ma, set, zoom, setZoom }): JSX.Element
```

Proportions, the gaps that `mode` supports, "Shrink while zoomed" and the size while zoomed. The gaps and proportions belong to the layout `mode`; the shrink settings are zoom settings.

### Used by

- `CameraPanel.tsx` and `hud/settings/tabs/LayoutTab.tsx`.
