# src/editor/hooks/assets/assets.ts

What the user brought for graphics. It is the same in every project, so the Graphics page, the menus and the Ask read this one list.

## assetsNow

```ts
export const assetsNow = (): readonly Asset[]
```

The list as it is, for menus that are built when they open.

## loadAssets

```ts
export async function loadAssets(): Promise<void>
```

Reads it again. When that fails the old list stays.

## putAsset

```ts
export const putAsset = (a: Asset): Asset
```

Puts an asset on top of the list, also one that is on it already. What TCursor made comes in this way.

## addAsset

```ts
export const addAsset = async (path: string): Promise<Asset>
```

Adds a file and puts it first.

## dropAssets

```ts
export async function dropAssets(files: readonly File[]): Promise<string | null>
```

Adds files that were dropped and puts them first. Gives back why something was left out, if anything was.

## keepGraphic

```ts
export const keepGraphic = async (art: Art, name: string): Promise<Asset>
```

Keeps a drawing for other videos.

## renameAsset

```ts
export async function renameAsset(id: string, name: string): Promise<void>
```

Another name.

## removeAsset

```ts
export async function removeAsset(id: string): Promise<void>
```

Takes one away.

## useAssets

```ts
export function useAssets(): readonly Asset[]
```

The list in a component. It is read anew each time one opens, because the AI can add to it as well.
