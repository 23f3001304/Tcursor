# src/editor/hooks/input/useMoveModeGuard.tsx

Owns the editor's "Move it by hand" switch and guards turning it off. `camera_moves` keyframes override the fixed camera size and corner within the span they own, so going back to a fixed camera means removing them.

## useMoveModeGuard

```tsx
export function useMoveModeGuard(doc: EditDoc | null, applyOp: (op: EditOp) => Promise<EditDoc | null>,
  camDraftRef: RefObject<CamPose | null>): {
  moveMode: boolean;
  requestMoveMode: (next: boolean) => void;
  moveOffDialog: JSX.Element;
  moveOffOpen: boolean;
}
```

`requestMoveMode(next)` is the toggle handler wired to `CameraPanel`'s Switch: turning Move on sets the mode directly; turning it off *with* keyframes opens a `ConfirmDialog` ("Stop moving the camera?", which says how many spots will be removed) unless the user previously ticked "don't ask again" (persisted in `localStorage` under `tcursor_hide_move_off_warn`). Confirming clears every keyframe via one `remove_camera_move` per entry and turns the mode off, so the fixed size and corner take effect again.

**Turning off also drops the unsaved drag** (`camDraftRef.current = null`, in `off`, on every path that ends the mode). *Why here:* the composite draws `camDraftRef` in preference to the keyframes, the span rule and the smart webcam action (`frameCamLayout`), and nothing else clears it when the mode ends - so a drag left behind kept the PiP on its dragged pose for the whole playback after Move mode was off, while the paused frame (the Rust one) looked right (bug sweep 2026-09-15). The draft is also cleared by the panel's keep-spot button and by a real playhead move. Render `moveOffDialog` somewhere in the editor tree (it is a fixed-position scrim). `moveOffOpen` (bug-sweep-2 Task 8, M4) is the same `pending` state `moveOffDialog`'s `open` prop already gets, re-exposed so `Editor` can fold this ConfirmDialog into its `modalOpen` check for `useEditorKeymap` - a keyboard shortcut must be just as inert behind this dialog as behind any other.

`clearKeyframes`, `requestMoveMode` and `confirm` are `useCallback`s that do not depend on the playhead, so `requestMoveMode` keeps its identity across ticks.
