# src/editor/timeline/menus/parts.tsx

Shared pieces for building timeline menus.

## icon

```tsx
export const icon = (I: typeof IconCheck) => JSX.Element
```

An icon at menu size.

## Choice

```ts
export type Choice<T> = readonly [label: string, value: T, more?: string]
```

## choices

```ts
export const choices = <T,>(all: readonly Choice<T>[], now: T | undefined, set: (v: T) => void): MenuItem[]
```

Rows with a tick on the current value.

## nearest

```ts
export const nearest = <T extends number>(all: readonly Choice<T>[], now: number, within = 0.02): T | undefined
```

The preset close to `now`, so a stored value with rounding still gets its tick.

## allOf

```tsx
export function allOf(p: ShellProps, track: TrackId): MenuItem[]
```

"Select all" and "Clear this track", or nothing when the track is empty.
