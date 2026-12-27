# src/hud/home/HomePage.tsx

The first screen: what the recording will look like, the four things that go into it, and Record.

## HomePage

```ts
export function HomePage(props: {
  targets: DisplayInfo[]; screenId: string | null; mics: AudioInfo[] | null; micId: string | null;
  cameras: CameraInfo[] | null; camId: string | null;
  cam: { ref: RefCallback<HTMLVideoElement>; on: boolean; failed: boolean };
  choices: Choices; choose: (patch: Partial<Choices>) => void;
  look: ModeAppearance | undefined; paper: string; exporting: number | null;
  onScreens: () => void; onRecord: () => void;
}): JSX.Element
```

- The preview is `Frame` with the settings' own layout (`look`), the live picture of the chosen screen or window (`useLive`) and the live camera.
  With the camera off, or none connected, there is no bubble at all.
- A row's words choose the device and its switch turns it on or off. Neither does the other's job.
- With no camera or microphone connected, its row says so and has no switch and no list.
- `exporting` - 0 to 100 while an export runs, else `null`.

### Used by

- `src/hud/Hud.tsx`.
