# src/editor/model/objects.ts

What an effect is for, read from the project and written back as edits.

## Side

```ts
type Side = "all" | "one" | "rest";
```

Everything, one object, or all but one.

## sideOf

```ts
const sideOf
```

Which of the three it is.

## objectOf

```ts
const objectOf
```

An object by its id.

## nextObjectId

```ts
function nextObjectId(all: readonly FilmObject[]): string
```

The id the next object gets, the same as the Rust side gives it.

## onOps

```ts
function onOps(doc: EditDoc, ids: readonly string[], object: string | null, rest: boolean): EditOp[]
```

The edits that make some blocks work on everything, on an object, or on all but it. A spotlight has only the object.

## keepOps

```ts
function keepOps( doc: EditDoc, ids: readonly string[], picked: { id: string | null; rest: boolean; draft: FilmObject }, ): EditOp[]
```

The edits that keep what was just picked and use it for the blocks, as one step back.
