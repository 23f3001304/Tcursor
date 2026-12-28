# src/shared/math/scenes.ts

Scenes, as in `src-tauri/src/edit/scene.rs`: clips whose time lies after the end of the recording.

## SHORTEST_SCENE_MS

```ts
export const SHORTEST_SCENE_MS = 200;
```

As in `sceneops.rs`.

## LONGEST_SCENE_MS

```ts
export const LONGEST_SCENE_MS = 600_000;
```

As in `sceneops.rs`.

## isScene

```ts
export const isScene = (doc: Pick<EditDoc, "clip_ms">, c: Clip): boolean
```

Whether a clip has no recording.

## withScenes

```ts
export const withScenes = (doc: Pick<EditDoc, "clip_ms" | "clips">, recordedMs: number): number
```

How long the recording and its scenes are together. The timeline is this long.

## timeMapOf

```ts
export function timeMapOf(doc: EditDoc, recordedMs: number): TimeMap
```

The map of an edit with its scenes, like `TimeMap::of` in Rust.

## inScene

```ts
export const inScene = (map: TimeMap, clipMs: number): boolean
```

Whether a moment lies on a scene.

## sceneSegment

```ts
export const sceneSegment = (map: TimeMap, s: Segment): boolean
```

Whether a segment is one.

## sceneAtOut

```ts
export function sceneAtOut(map: TimeMap, outMs: number): boolean
```

Whether the finished video shows a scene at that moment.
