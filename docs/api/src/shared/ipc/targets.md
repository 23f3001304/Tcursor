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

## lookOpen

```ts
export const lookOpen: (id: number, target: string, maxW: number) => Promise<void>
```

Begins a live look at one screen or window, at least `maxW` pixels wide where the target is that wide. There is one look at
a time: a higher number ends the one before, a lower number is refused.

## lookNext

```ts
export const lookNext: (id: number) => Promise<ArrayBuffer>
```

The next picture as a JPEG, as soon as something changed. Empty once the look is over.

## lookStop

```ts
export const lookStop: (id: number) => Promise<void>
```

Ends the look with this number.

### Used by

- `src/hud/preview/pictures/watch.ts` - all three.
