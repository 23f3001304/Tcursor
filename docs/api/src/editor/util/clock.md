# src/editor/util/clock.ts

Times as text and back.

## clock

```ts
export function clock(ms: number, digits: 0 | 1 | 2 = 1): string
```

`m:ss` with `digits` decimals. It rounds first and then splits, so 59.96 s shows as `1:00.0`, not `0:60.0`. Negative input is 0.

## parseClock

```ts
export function parseClock(text: string): number | null
```

Reads `m:ss`, plain seconds, and a trailing `s` or `sec`. Anything else is `null`.

## seconds

```ts
export const seconds: (ms: number, digits = 1) => string
```

`"2.5 s"`.

### Behaviours

- `pads seconds and carries a rounded minute`
- `reads minutes, bare seconds and a unit`
- `refuses anything that is not a time`
- `reads back what clock prints`
