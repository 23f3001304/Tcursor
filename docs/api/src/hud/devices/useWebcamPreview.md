# src/hud/devices/useWebcamPreview.ts

The live camera picture. It keeps one stream across every place that shows it, so the bubble on the card and the one in the pill are the same camera.

## useWebcamPreview

```ts
export function useWebcamPreview(deviceId: string | null, enabled: boolean): {
  ref: RefCallback<HTMLVideoElement>; stream: () => MediaStream | null; on: boolean; failed: boolean;
}
```

- `deviceId` - the camera, or `null` for any. An id is asked for exactly, so the webview never swaps in another one.
- `enabled` - off stops the camera and turns its light off.
- `ref` - for the `<video>`. It gives the element the running stream whenever it mounts, and lets go of it when it
  leaves, but only if a newer element has not taken its place.
- `stream` - the running stream, for the webcam recorder.
- `on` - a stream is running. `failed` - it was asked for and did not start, or it died.

A stream that arrives after the request was given up is stopped at once. While the camera is wanted but not running,
a device change tries again, so plugging it back in is enough.

### Used by

- `src/hud/Hud.tsx`.
