# src/hud/preview/pictures/usePicture.ts

Pictures of screens and windows, one request at a time.

## usePicture

```ts
export function usePicture(id: string | null, maxW: number, everyMs: number | null): string | null
```

- `id` - the screen or window. A picture of another `id` is never returned.
- `everyMs` - ask again after this time, or after 8 seconds when there was no picture. `null` asks once.
- All requests in the window share one queue, so a page of twenty windows does not take twenty pictures at once. One
  whose tile has gone is skipped. Nothing is asked for while the window is minimised.
- A failure is a `null`, never an error: the drawn screen stands in.

### Used by

- `src/hud/pages/ScreensPage.tsx`.
