# src/editor/panels/camera/CameraPanel.tsx

The Camera page of the tools sidebar: where the webcam sits, its shape and size, and moving it by hand. What it changes is the layout at the playhead. Shown by `shell/side/SectionPage.tsx`.

## CameraPanel

```tsx
export function CameraPanel({ doc, onSaveSettings, applyOp, moveMode, onMoveModeChange, camDraftRef }: {
  doc: EditDoc;
  onSaveSettings: (s: EditDoc["settings"]) => void;
  applyOp: (op: EditOp) => Promise<EditDoc | null>;
  moveMode: boolean;
  onMoveModeChange: (v: boolean) => void;
  camDraftRef: RefObject<CamPose | null>;
})
```

The settings it edits are those of the mode at the playhead (`layoutAtPlayhead`). In screen-only parts it only says the camera is hidden. In any mode other than `screen` it names the layout the changes apply to.

- **Move it by hand** turns on the drag handle on the picture. While on, a button keeps or updates the spot at the playhead (`useSpot`), and Size and shape write to that spot. The shape choice adds "Same", meaning the layout's own shape.
- **Fixed** (switch off): Corner cards for modes that have a corner, shape, Size, and Roundness for the rounded shape. These write to `doc.settings.appearance`.
- `CameraRing`, then a fold with `CameraTuning` (which also edits the zoom settings) and "Reset camera" (`resetLayout`).
