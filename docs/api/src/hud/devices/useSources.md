# src/hud/devices/useSources.ts

The kept choices and the devices that are really there, put together: what this take would record right now.

## useSources

```ts
export function useSources(): {
  choices: Choices; choose: (patch: Partial<Choices>) => void;
  camLive: boolean; setCamLive: (live: boolean) => void;
  targets: DisplayInfo[]; findTargets: () => void; mics: AudioInfo[] | null; cameras: CameraInfo[] | null;
  screenId: string | null; micId: string | null; camWanted: string | null; camId: string | null;
  camOn: boolean; micOn: boolean;
}
```

- `camOn` and `micOn` are the switch and the device together: with no camera connected the camera is off whatever the
  switch remembers, so nothing in the window pretends there is one. The switch itself is kept for when it returns.
- `camWanted` is what to ask the webview for and `camId` is what to show as chosen; see `wantedId`.
- `setCamLive` is told by `Hud` when the preview starts or stops.

### Used by

- `src/hud/Hud.tsx`.
