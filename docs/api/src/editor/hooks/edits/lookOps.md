# src/editor/hooks/edits/lookOps.ts

The changes for an effect that somebody made, as `makeLooks` sends them.

## madeOps

```ts
export function madeOps(k: Look, next: MadeChange, look?: string): EditOp[]
```

Another effect in place of the one that is here, without what the sliders of the old one were set to. Naming the ready-made one it already began with would change nothing, so that name is taken off first.

## swapMadeOps

```ts
export function swapMadeOps(k: Look, t: Thing, dur: number): EditOp[]
```

The same for a card. A block that had the natural length gets that of the new effect, a length the person chose stays. A text stays a text.

## resetOps

```ts
export function resetOps(k: Look): EditOp[]
```

The strength, every setting, the parts and the moments back to how the effect came. One that began with a ready-made one goes back to that. The times and the box stay.

### Behaviours

- `takes its place, its length and none of the old settings`
- `keeps a length somebody set, and moves to the place the new one works on`
- `stays a text on a text`
- `forgets which one it was first, or naming it once more would change nothing`
- `goes back to the ready-made one, or only puts the sliders back when there is none`
