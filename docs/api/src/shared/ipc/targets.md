# src/shared/ipc/targets.ts

Pictures of what can be recorded.

## targetThumbnail

```ts
export const targetThumbnail: (id: string, maxW: number) => Promise<string | null>
```

A JPEG data URL of one screen or window (`list_displays`' `id`), at most `maxW` pixels wide, or `null` when it cannot
be pictured, such as a minimised window.

### Used by

- `src/hud/preview/pictures/usePicture.ts`.
