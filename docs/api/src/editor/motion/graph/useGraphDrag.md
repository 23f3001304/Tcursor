# src/editor/motion/graph/useGraphDrag.ts

The hands of the graph: drags, arrow keys, Delete and double-click. It keeps a draft while the pointer is down and hands patches to the page.

## GraphSel

```ts
export interface GraphSel { ramp: "in" | "out"; key: number }
```

The selected point.

## useGraphDrag

```ts
export function useGraphDrag(input: GraphInput, onCommit: (patch: GraphPatch) => void, retimeable = true)
  : { model, selected, handlers, live }
```

- `model` is built at the svg's measured width.
- `live` is the input with the draft in it.
- `handlers` go on the svg, on each point and on each handle.

**One edit, one commit.** Moves are debounced by 80 ms and flushed when the pointer goes up, and on unmount, so nothing is lost when the page closes during a drag. Keys and double-clicks commit at once.

**The scale is frozen during a drag** (`heldMs`), see `shownMs` in `graphModel.md`.

The draft is dropped when the input changes, which is how the saved value takes over.
