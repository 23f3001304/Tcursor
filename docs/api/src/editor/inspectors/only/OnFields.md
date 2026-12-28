# src/editor/inspectors/only/OnFields.tsx

The row at the top of an effect's page that says what it is for.

## OnProps

```ts
interface OnProps { ids: readonly string[]; doc: EditDoc; // What it is for now. A spotlight has only the object. only: Only | undefined; sides: SideOption[]; // Whether its edge can be changed, and whether it can stay near the object. edge: boolean; objects: Objects; picking: Picking; hasWebcam: boolean; onApply: (op: EditOp) => Promise<unknown>; }
```

The blocks, the choices, and what was found.

## OnFields

```ts
function OnFields({ ids, doc, only, sides, edge, objects, picking, hasWebcam, onApply }: OnProps)
```

Everything, one object, or all but one. Objects that are there are picked by name, a new one in the picture. While one is looked for it says how far that is and about how long it still takes. The fields for its edge are folded away.
