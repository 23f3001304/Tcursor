# src/editor/panels/effects/gallery/ThingArt.tsx

The picture of a thing that can be added.

## useStills

```ts
export function useStills({ folder, timeMsRef, dur }): Stills
```

The pictures of this project (`stills.ts`), drawn from the frame at the playhead, or from early in the recording when it stands at the start.

## StillArt

```tsx
export function StillArt({ looks, mark, pics }: { looks: string; mark: Mark; pics: Stills }): JSX.Element
```

The pictures the engine draws for these keys, with a space between them. The page of a free text uses it for styles, textures and motions. When the keys change, as they do with another style of graphics, the old picture stays until the new one is there.

## ThingArt

```tsx
export function ThingArt({ of, pics }: { of: Thing; pics: Stills }): JSX.Element
```

A ready text shows itself. An effect shows this recording with the effect on it, and a mix shows strips of its first three. Until the pictures are there, or when they cannot be made, it is the icon of the group. A ready-made effect has a picture under its own name (`madeStill`), and so has a kept one that began with it. One that did not keeps the icon. A card asks for its picture only while it is in sight. A sound shows its wave. A graphic has a picture under its own name, and a file that is a picture shows itself (`pic`). The older things keep their drawn pictures.
