# src/hud/preview/pictures/usePicture.ts

Pictures of screens and windows, one request at a time.

## usePicture

```ts
export function usePicture(id: string | null, maxW: number, live: boolean): string | null
```

- `id` - the screen or window. A picture of another `id` is never returned.
- `live` - ask again every 2 seconds, or 8 after a miss. Off asks once.
- All requests in the window share one queue, so a page of twenty windows does not take twenty pictures at once. One
  whose tile has gone is skipped. Nothing is asked for while the window is minimised.
- A failure is a `null`, never an error: the drawn screen stands in.

### Used by

- `src/hud/home/HomePage.tsx`, `src/hud/pages/ScreensPage.tsx`.
