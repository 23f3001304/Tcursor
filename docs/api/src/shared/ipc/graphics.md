# src/shared/ipc/graphics.ts

The commands for graphics and for what the user brings.

## graphicTry

```ts
export const graphicTry = (art: Art, change: ArtChange): Promise<Art>
```

The drawing with the change on it, without saving. It fails with a sentence that says what is wrong.

## graphicArea

```ts
export const graphicArea = (art: Art, page: [number, number], window: [number, number]): Promise<Area>
```

The room its parts take at rest, in parts of what it lies on, before it is moved as a whole.

## Sign

```ts
export interface Sign { name: string; lines: string[] }
```

An icon with its outlines in a square of 24 units. One whose name ends in "-filled" is a solid shape.

## graphicIcons

```ts
export const graphicIcons = (words: string): Promise<Sign[]>
```

Icons that fit these words, the best first.

## Asset

```ts
export interface Asset { id; name; kind; size; frames; fps; parts; moves; from; added_ms; made; thumb }
```

Something the user keeps for graphics. `made` says from which words TCursor made it.

## assetList

```ts
export const assetList = (): Promise<Asset[]>
```

All of them, the newest first.

## assetAdd

```ts
export const assetAdd = (path: string): Promise<Asset>
```

Adds a file.

## assetDrop

```ts
export async function assetDrop(files: readonly File[]): Promise<{ assets: Asset[]; missed: string | null }>
```

Sends the bytes of dropped files, one after the other, and then adds all of them together.

## assetKeep

```ts
export const assetKeep = (art: Art, name: string): Promise<Asset>
```

Keeps a drawing of a video for others.

## assetRename

```ts
export const assetRename = (id: string, name: string): Promise<Asset>
```

Another name.

## assetRemove

```ts
export const assetRemove = (id: string): Promise<void>
```

Takes it off the shelf. Videos have their own copy.

## ASSET_FILES

```ts
export const ASSET_FILES: string[]
```

The endings of the files that can be added.
