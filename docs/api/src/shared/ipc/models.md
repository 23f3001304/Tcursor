# src/shared/ipc/models.ts

What can be downloaded for this computer (`packs/commands.md`).

## ModelKey

```ts
export type ModelKey
```

The key of each one. The same as in Rust, which a test over there checks through `copy.ts`.

## ModelState

```ts
export type ModelState = "missing" | "part" | "waiting" | "fetching" | "failed" | "ready"
```

How one of them is.

## ModelLine

```ts
export interface ModelLine { key: ModelKey; bytes: number; have: number; state: ModelState; why: string }
```

One of them.

## Models

```ts
export interface Models { nth: number; packs: ModelLine[]; folder: string; free: number | null; card: { all: number; free: number } | null; moving: boolean; why: string }
```

All of them, where they lie, and what is free there and on the graphics card. The answer with the higher `nth` knows more.

## ModelsFar

```ts
export interface ModelsFar { key: ModelKey | "folder"; far: number }
```

How far one of them is, or the moving.

## modelsAll

```ts
export const modelsAll
```

How everything is.

## modelsFetch

```ts
export const modelsFetch
```

Downloads one. Only a button that names the size calls it.

## modelsStop

```ts
export const modelsStop
```

Stops one, or the moving.

## modelsRemove

```ts
export const modelsRemove
```

Takes one away.

## modelsMove

```ts
export const modelsMove
```

Moves everything to another folder.

## onModels

```ts
export const onModels
```

Hears when something changed.

## onModelsFar

```ts
export const onModelsFar
```

Hears how far one is.
