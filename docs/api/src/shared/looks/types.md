# src/shared/looks/types.ts

The shape of one effect in the project, and of a change to it. In the code an effect is a "look", so it is not mixed up with the four older `effects` regions; the interface says "effect" for both. The Rust twin is `src-tauri/src/edit/look.rs`.

## Rect4

```ts
export type Rect4 = [number, number, number, number];
```

`[x, y, w, h]` in fractions of the recording.

## LookValue

```ts
export type LookValue = number | string;
```

What a setting holds: an amount from 0 to 1, or a word (a choice, a colour as `#rrggbb`, or the person's own text).

## Look

```ts
export interface Look {
  id: string; look: string; start_ms: number; end_ms: number;
  whole: boolean; strength: number; set?: Record<string, LookValue>;
  rect?: Rect4; parts?: Rect4[]; stills?: number[]; words?: Words; made?: Made; stand?: Stand; only?: Only; layer: number;
}
```

- `look` is the key in the catalogue.
- `whole` means on from start to end. The times are kept, so switching it off puts the block back where it was.
- `set` holds only what differs from the catalogue. So do `rect`, `parts` and `stills`: when they are missing the engine chooses (the pointer, the parts it finds, moments spread over the block).
- `made` is an effect that somebody made (`shared/made/types.md`), whole. On a free text it works on the letters.
- `only` is the object it is for (`objects/types.md`). Missing means everything.
- `stills` are moments of the recording, in ms.

## LookChange

```ts
export interface LookChange { look?; start_ms?; end_ms?; whole?; strength?; set?; rect?; parts?; stills?; words?; made?; stand?; only?; layer? }
```

A field that is missing stays as it is. `null` for a setting puts back the catalogue's value, and `null` for `rect` takes the box away. `null` for `made` takes the effect off a text, and `null` for `only` puts the effect on everything again.

## Stand

```ts
export interface Stand { at?: [number, number]; size?: number; turn?: number; alpha?: number; light?: number; dark?: number; soft?: number }
```

How the words of a ready-made title are moved from where they usually are (`edit/stand.md`).
