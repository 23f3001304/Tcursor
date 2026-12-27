# src/shared/made/recipes.ts

The ready-made effects. They are read from the files the engine uses, so both always know the same.

## Ready

```ts
export interface Ready {
  key: string; name: string; group: string; secs: number; best?: number;
  say: string; words?: WordsChange; made: MadeChange;
}
```

`made` is a change of a plain effect. One that works on words brings some to begin with. `best` is the moment its picture is taken at.

## READY_GROUPS

```ts
export const READY_GROUPS: readonly Group[]
```

The headings of the ready-made effects, in order. Those that work on words share theirs with the ready texts (`TEXT_GROUPS`).

## READY

```ts
export const READY: readonly Ready[]
```

## readyOf

```ts
export const readyOf = (key: string | undefined): Ready | undefined
```

## madeStill

```ts
export const madeStill = (key: string): string
```

The name under which the engine draws a picture of one (`look_stills`).

## madeOf

```ts
export const madeOf = ({ key, name, say, made }: Ready): Made
```

The whole effect, as it lies on the timeline right after it was added.

## readyFor

```ts
export function readyFor(k: Pick<Look, "look">): readonly Ready[]
```

The ones that can take the place of what is on this block: words stay words, and a change from one clip to the next stays one.

### Behaviours

- `each have a name, a length and a group that exists`
- `lie on places the catalogue knows`
- `bring words exactly when they work on words`
- `are offered in place of one of their own kind`
