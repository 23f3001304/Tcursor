# src/editor/hooks/edits/makeAuto.ts

The two automatic jobs that need no AI: zoom where the person clicked, and cut the quiet parts.

## AutoIo

```ts
export interface AutoIo {
  edits: Edits; clicks: () => Promise<Zoom[]>; zooms: () => readonly Zoom[];
  quiet: () => readonly Span[]; say: (text: string) => void;
}
```

## apart

```ts
export const apart = (found: readonly Zoom[], have: readonly Zoom[]): Zoom[]
```

The found zooms that do not overlap one the person already has, so their own zooms are never doubled.

## makeAuto

```ts
export function makeAuto(io: AutoIo): { zoomClicks: () => Promise<number>; cutQuiet: () => Promise<number> }
```

Both return how many were added, and always say why when the answer is none. Each sends one operation.

## Auto

```ts
export type Auto = ReturnType<typeof makeAuto>
```
