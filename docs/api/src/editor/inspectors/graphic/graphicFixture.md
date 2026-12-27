# src/editor/inspectors/graphic/graphicFixture.tsx

The shared setup for tests of the page of a graphic.

## settle

```ts
export const settle = () => Promise<void>
```

Waits until something typed or dragged was sent.

## show

```ts
export async function show(graphic: string, over?: Partial<Art>, ids?: string[]): Promise<void>
```

Opens the page of a ready-made graphic, or of several of the same one.

## sent

```ts
export const sent = () => ArtChange[]
```

Every change of the drawing that was sent.

## last

```ts
export const last = () => ArtChange
```

The last of them.

## field

```ts
export const field = (label: string) => HTMLInputElement
```

A field or a button by its name.

## write

```ts
export async function write(label: string, value: string): Promise<void>
```

Types into a field and waits.

## layer

```ts
export const layer = (name: string) => Promise<void>
```

Opens a layer by its name.
