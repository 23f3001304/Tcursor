# src/hud/take/pill/TakeBar.tsx

The recorder during a take: one 62px pill, because it lies over the screen being recorded.

## TakeBar

```ts
export function TakeBar({ starting, paused, saving, savePct, elapsed, err, micOn, sysOn, live, read, camRef, camOn, camLive, toggle, togglePause, sources, onSources }: {
  starting: boolean; paused: boolean; saving: boolean; savePct: number; elapsed: number; err: string | null;
  micOn: boolean; sysOn: boolean; live: boolean; read: () => { mic: number; sys: number };
  camRef: RefCallback<HTMLVideoElement>; camOn: boolean; camLive: boolean;
  toggle: () => void; togglePause: () => void; sources: boolean; onSources: () => void;
}): JSX.Element
```

From left to right: the camera, the dot and the time, the level, Sources, Pause, and Stop as the only red button.

- **A source that is off is not in the pill.** No crossed-out camera, no struck microphone; the level takes the room
  that is left (`meterSize`).
- **Starting** - from the click until the capture runs: the dot is a ring, the time is dim, and the buttons wait. Stop
  keeps its red, because the button that was just clicked became it.
- The camera's icon lies under its picture, so while the camera starts there is an icon and not an empty disc.
- `err` - the take goes on, but something is wrong. An amber mark whose words are in its tooltip.
- **Paused** - the dot holds still and dims, the level says Paused, Pause becomes Resume.
- **Saving** - the word, the percentage and a line that fills. No buttons: there is nothing to do but wait.
- Everything but the buttons and the warning lets the pointer through, so a press anywhere else drags the window.
- There is no minimise or close. Closing the window another way still saves the take (`stopForClose`).

### Used by

- `src/hud/Hud.tsx` - `StateSwap`'s `pill` child.
