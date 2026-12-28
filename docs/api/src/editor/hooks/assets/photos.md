# src/editor/hooks/assets/photos.ts

The photographs that come with TCursor, for the Graphics page and for picking the picture of a part or a row.

## load

```ts
async function load(): Promise<void>
```

Asks for them once. After an error the next page asks again.

## usePhotos

```ts
export function usePhotos(): readonly Asset[]
```

The list, empty until it is there.
