# src/hud/demo/steps.ts

What kinds of steps there are and what each of them needs.

## KINDS

```ts
export const KINDS: Kind[]
```

The kinds in plain words, with what stands in their empty fields.

## KEYS

```ts
export const KEYS: { value: string; label: string }[]
```

The keys a step can press. The same list as in `src-tauri/src/shoot/steps/mod.rs`.

## SIDES

```ts
export const SIDES: { value: Side; label: string; by: [number, number] }[]
```

The ways something can be dragged, each a quarter of the picture.

## kindOf

```ts
export const kindOf: (act: Act) => Kind | undefined
```

The kind of an act.

## sideOf

```ts
export function sideOf([x, y]: [number, number]): Side
```

The way a drag goes mostly.

## as

```ts
export function as(act: Act, was?: DemoStep): DemoStep
```

The same step as another act. Its name stays when the new act has one too.

## complete

```ts
export const complete: (s: DemoStep) => boolean
```

Whether everything the step needs is filled in.
