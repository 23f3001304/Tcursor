# src/editor/timeline/engine/view/live.ts

The animated position of every block: springs, appearing and leaving.

## Live

```ts
export interface Live { b: Block; s; e; row; vs; ve; vr; born; solid; lift; glow; gone }
```

`s`, `e` and `row` are where the block is drawn now. `solid` goes from dashed suggestion (0) to real (1).

## SettleInput

```ts
export interface SettleInput { blocks; hints; held; hovered; now; dt; scale; still; delay }
```

## LiveBlocks

```ts
export class LiveBlocks {
  reset(): void
  settle(q: SettleInput): boolean
}
```

`settle` moves everything one frame and returns whether anything still moves. A held block follows the pointer exactly. With reduced motion (`still`) nothing glides. The blocks present at first load appear without animation. A removed block stays for 180ms to shrink away.

### Behaviours

`live.test.ts`: no animation at open; glides then goes quiet; a held block stays under the pointer; a removed one shrinks first; reduced motion.
