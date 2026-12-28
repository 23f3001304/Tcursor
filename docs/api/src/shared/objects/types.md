# src/shared/objects/types.ts

The objects of a recording, as the project keeps them. The Rust side is `edit/object.rs`.

## ObjectKind

```ts
type ObjectKind = "box" | "thing" | "person";
```

A box with straight sides, a thing of any shape, or the person in front of the webcam.

## FilmObject

```ts
interface FilmObject { id: string; name: string; of: "screen" | "cam"; kind: ObjectKind; at_ms: number; rect?: Rect4; // x, y, and 1 for a place on it or 0 for one that is not. points?: [number, number, number][]; round?: number; start_ms: number; end_ms: number; }
```

An object with the moment it was found at and the time it is there. `round` is in points of a picture 1080 high.

## ObjectChange

```ts
type ObjectChange = Partial<Omit<FilmObject, "id" | "rect">> & { rect?: Rect4 | null; }
```

The fields of a new object or of a change.

## Only

```ts
interface Only { object: string; rest?: boolean; soft?: number; grow?: number; reach?: number; }
```

What an effect is for: one object, or with `rest` everything but it. `soft`, `grow` and `reach` are in points of a picture 1080 high.
