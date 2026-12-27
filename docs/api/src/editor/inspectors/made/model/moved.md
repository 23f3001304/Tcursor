# src/editor/inspectors/made/model/moved.ts

What a change of an effect does to the values of its sliders.

## madeChange

```ts
export function madeChange(k: Look, change: MadeChange): LookChange
```

The values are kept by the short names of the sliders. One follows when its short name changes, and nothing stays behind of a slider that is gone.

### Behaviours

- `takes the value along when only the short name is another`
- `leaves nothing behind of a slider that is gone`
- `says nothing about sliders that stay, or that were never moved`
