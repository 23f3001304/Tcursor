# src/editor/inspectors/free/motion/marks/marks.ts

What a new shape begins with.

## newMark

```ts
export const newMark = (shape: Shape): Mark
```

A shape with a place and a size, so that there is something to see at once: around its part, under it, or beside it.

## nameOfMark

```ts
export const nameOfMark = (m: Mark): string
```

### Behaviours

- `begins every shape with something that can be seen`
- `writes a formula of one shape and keeps the others`
- `names the words that a choice of the AI is about`
