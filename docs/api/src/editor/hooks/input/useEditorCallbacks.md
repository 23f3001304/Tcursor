# src/editor/hooks/input/useEditorCallbacks.ts

The editor's user-gesture handlers, with stable identities so the memoized tree does not re-render on every playhead tick.

## useEditorCallbacks

```ts
export function useEditorCallbacks(args: {
  applyOp: (op: EditOp) => Promise<EditDoc | null>;
  sel: string | null;
  dur: number;
  time: TimeStore;
  trimRangeRef: RefObject<{ inMs: number; outMs: number }>;
  setPlaying: (fn: boolean | ((p: boolean) => boolean)) => void;
  setAimOn: (v: boolean) => void;
  setMuted: (fn: (m: boolean) => boolean) => void;
  requestMoveMode: (want: boolean) => void;
}): { onTime, aimAt, onMoveMode, onSeek, onPlayToggle, onAspect, onMuteToggle }
```

`applyOp` comes in as an argument because other hooks need it before this one can run. The playhead is read from the time store and the trim range from a ref at call time, so neither is a dependency.

- `onTime(ms)` sets the playhead. At or past the trim's out point it parks exactly on it and stops playback.
- `aimAt(x, y)` re-aims the selected zoom at a fixed point.
- `onMoveMode(want)` turns aim mode off before asking for Move mode, since the two stage gestures exclude each other.
- `onSeek(ms)` stops playback and moves the playhead.
- `onPlayToggle()` flips playback. Starting from outside the trim range first jumps to its in point.
- `onAspect(aspect)` applies `set_aspect`.
- `onMuteToggle()` flips `muted`.

Used by `Editor`.
