# src/editor/timeline/engine/pointer/carry.ts

Shows where a card dragged from a list would land.

## Carried

```ts
export interface Carried { probe: Block; name: string }
```

## carryOver

```ts
export function carryOver(line: Engine, what: Carried | null, e?: { clientX: number; clientY: number }): boolean
```

Sets the engine's drop preview, snap guide and tip. Returns false, and clears them, when the pointer is off the timeline or there is no spot. Call it with `null` to clear.

## landIt

```ts
export function landIt(line: Engine): (Span & { row: number }) | null
```

Takes the previewed spot and clears the preview.
