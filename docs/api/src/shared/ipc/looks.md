# src/shared/ipc/looks.ts

The commands for effects: their still pictures, and the size and the checks of a free text. `src/shared/ipc.ts` passes it on, so callers import it from there.

## LookStill

```ts
export interface LookStill { look: string; jpeg: string }
```

`jpeg` is base64.

## lookStills

```ts
export const lookStills = (folder: string, atMs: number, looks: readonly string[], width: number): Promise<LookStill[]>
```

Each effect in `looks` drawn on the frame of this recording at `atMs`, `width` pixels wide. Ask for a few at a time (`panels/effects/gallery/stills.ts` does).

## Area

```ts
export type Area = [left: number, top: number, right: number, bottom: number]
```

In parts of the page, or of the window for a text that lies on it.

## freeTextArea

```ts
export const freeTextArea = (words: Words, page: [number, number], window: [number, number]): Promise<Area>
```

The room a free text takes at rest, without its own turn. Its middle is always `spot.at`.

## freeTextTry

```ts
export const freeTextTry = (words: Words, change: WordsChange): Promise<Words>
```

What the text becomes with this change. It fails with a sentence that says what is wrong, and changes nothing.

## madeTry

```ts
export const madeTry = (made: Made, change: MadeChange): Promise<Made>
```

What an effect becomes with this change. It fails with a sentence that names the formula that is wrong, and changes nothing.

### Used by

- `src/editor/panels/effects/gallery/stills.ts`.
- `src/editor/stage/words/useWordBoxes.ts`, `src/editor/inspectors/free/formula/OwnFormula.tsx`.
- `src/editor/inspectors/made/formulas/model/useDraft.ts`.
