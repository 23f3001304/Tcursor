# src/hud/devices/useDevices.ts

Asks what can be recorded, and asks again whenever Windows says a device came or went.

## CameraInfo

```ts
export interface CameraInfo { id: string; label: string }
```

One camera, from the webview.

## listCameras

```ts
export const listCameras: () => Promise<CameraInfo[]>
```

The cameras the webview knows. One without a name becomes "Camera 1", "Camera 2"; names arrive once a camera was opened.

## useDevices

```ts
export function useDevices(camLive: boolean): {
  targets: DisplayInfo[]; findTargets: () => void;
  mics: AudioInfo[] | null; cameras: CameraInfo[] | null;
}
```

- `mics` and `cameras` are `null` until the first answer. That is different from an empty list: "Looking for one" is
  not "No microphone found".
- Each list is asked for on its own, so one that fails does not empty the others.
- `findTargets` asks for the screens and windows again; the picker calls it when it opens, since windows come and go.
- `camLive` asks for the cameras again once one is running, because that is when their names appear.

### Used by

- `src/hud/devices/useSources.ts`.
