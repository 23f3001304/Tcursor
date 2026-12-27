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

## SAY_AFTER_MS

Looking at the clicks can take a few seconds. When it takes longer than this, the editor says what it is doing.

## makeAuto

```ts
export function makeAuto(io: AutoIo): { zoomClicks: () => Promise<number>; cutQuiet: () => Promise<number> }
```

Both return how many were added, and always say why when the answer is none. Each sends one operation. A second press while the first is still looking does nothing.

## Auto

```ts
export type Auto = ReturnType<typeof makeAuto>
```
