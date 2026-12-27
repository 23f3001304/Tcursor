# src/editor/stage/graphics/heldGraphic.ts

A graphic as something that can be held.

## GraphicBox

```ts
export interface GraphicBox { id; layer; stand; ground; area; page }
```

A graphic with the room of its parts at rest, and what it lies on.

## heldGraphic

```ts
export function heldGraphic(box: GraphicBox): Held
```

The engine moves, sizes and turns a graphic around the middle of the page, wherever its parts lie. A frame that is pulled keeps its own middle, so its place changes along with the size and the turn.

### Behaviours

- `lies where the parts are when nothing was moved`
- `follows the place, the size and the turn around the middle of the picture`
- `measures its parts on the window when it lies on that`
- `keeps its middle when it is turned or sized`
- `does not grow or shrink past what the engine takes`
- `snaps its middle to the middle of the picture`
