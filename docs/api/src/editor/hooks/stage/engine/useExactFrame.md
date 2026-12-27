# src/editor/hooks/stage/engine/useExactFrame.ts

Fetches the export's own frame for a paused playhead. The engine draws it (`preview_frame`), so what is judged while editing is a frame of the export.

## ExactFrame

```ts
export interface ExactFrame { key: string; img: HTMLImageElement }
```

The picture that is held and the key it was fetched for.

## SETTLE_MS

```ts
export const SETTLE_MS = 160;
```

How long the playhead has to rest before a frame is asked for, so a scrub does not send one request per step.

## exactKey

```ts
export function exactKey(outMs: number, editGen: number): string
```

The export's frame number at `outMs` and the edit generation. It changes with the instant or the project, so a stale frame never matches, and stays the same all through one picture of the export.

## wantsExact

```ts
export function wantsExact(playing: boolean, draft: boolean, folder: string, key: string, held: ExactFrame | null): boolean
```

True when paused, with a folder, with no unsaved drag, and the held frame is not this one. A drag is excluded because the engine reads the saved project, which does not know it yet.

## picture

```ts
function picture(url: string): Promise<HTMLImageElement>
```

Loads a data URL into an image.

## useExactFrame

```ts
export function useExactFrame(a: { folder, playing, outMs, draft, eager, editGen, dirtyRef }): RefObject<ExactFrame | null>
```

Keeps a ref to the newest frame and marks the canvas dirty when one arrives. `eager` skips the settle wait: it is set when only the engine can draw what is on, so there is nothing to show while waiting. One request runs at a time, and the next one asks for wherever the playhead is by then. The frame asked for is the start of the export frame (`msOf(frameOf(outMs))`). A failed request is dropped. A new folder clears the held frame.

### Used by

- `useEnginePicture.ts`.
