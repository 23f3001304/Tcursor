# src/editor/inspectors/free/model/motion/strength.ts

How strong a ready-made motion is.

## STRENGTHS

```ts
export const STRENGTHS = [LEAST, MOST] as const
```

The least and the most.

## strengthOf

```ts
export function strengthOf(w: WholeWords): number | null
```

Read back from the distances, next to those of the ready-made motion. `null` for a motion of your own.

## withStrength

```ts
export function withStrength(w: WholeWords, to: number): WordsChange
```

Scales distances, turns and sizes. Time, sight and colour stay.

### Behaviours

- `is read back from the distances, next to the ready-made movement`
- `leaves time, sight and colour alone`
- `is not there for a movement of your own`
