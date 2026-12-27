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

## swapGraphicOps

```ts
export function swapGraphicOps(k: Graphic, key: string, dur: number): EditOp[]
```

Another ready-made graphic in place of this one, with the person's words and rows where they fit (`shared/art/swap.ts`). The length follows the same rule. Nothing when it is that one already.

## resetOps

```ts
export function resetOps(k: Look): EditOp[]
```

The strength, every setting, the parts and the moments back to how the effect came. One that began with a ready-made one goes back to that. The times and the box stay. A graphic becomes what it was when it was added, in the style it has now, and goes back to its place. One that was drawn for this video only goes back to its place.

### Behaviours

- `takes its place, its length and none of the old settings`
- `keeps a length somebody set, and moves to the place the new one works on`
- `stays a text on a text`
- `forgets which one it was first, or naming it once more would change nothing`
- `goes back to the ready-made one, or only puts the sliders back when there is none`
- `is as long as the new one needs, unless somebody set a length`
- `is nothing to do when it is the same one`
- `goes back to how it came, in the style it has, and to its place`
