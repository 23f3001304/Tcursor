# src/shared/math/spring.ts

The spring easing for the preview, a copy of the Rust `export::spring`. The export is the reference, so a change here needs the same change there. The meaning of the curve is explained in `docs/api/src-tauri/src/export/spring.md`.

## SPRING_RANGE

```ts
export const SPRING_RANGE = { stiffness: [1, 2000], damping: [0, 200], mass: [0.1, 10] }
```

The limits the Rust side clamps to.

## SPRING_DEFAULT

```ts
export const SPRING_DEFAULT: [number, number, number] = [100, 10, 1];
```

What the bare word `"spring"` means.

## zeta

```ts
function zeta(stiffness: number, damping: number, mass: number): number
```

The damping ratio, with inputs clamped and a floor of 0.05.

## settleU

```ts
const settleU: (z: number) => number
```

The time at which the spring has settled to within 0.001. `p = 1` maps to it.

## resp

```ts
function resp(z: number, u: number): number
```

The step response, for the under, critically and over damped cases.

## spring

```ts
export function spring(stiffness: number, damping: number, mass: number, p: number): number
```

Exactly 0 at `p <= 0` (and for a `p` that is not finite) and exactly 1 at `p >= 1`. A lightly damped spring goes past 1 on the way.

### Used by

- `editor/timeline/model/layoutTrack.ts`.

## parseSpring

```ts
export function parseSpring(s: string | undefined | null): [number, number, number] | null
```

Reads `spring(k,c)` or `spring(k,c,m)`, clamped. `null` for anything else, including the bare word.

## formatSpring

```ts
export const formatSpring: (stiffness: number, damping: number, mass = 1) => string
```

Three decimals and all three values, the same text Rust writes, so the value comes back unchanged from the backend.

### Used by

- `editor/motion/bounce.ts`.

## springOf

```ts
export function springOf(easing: string | undefined | null): [number, number, number] | null
```

The values of any spring name, the bare word included, or `null` when the easing is not a spring.

### Used by

- `editor/motion/MotionField.tsx` and `editor/timeline/model/layoutTrack.ts`.

### Behaviours

- `matches the Rust parity table to 1e-4`
- `has exact endpoints on every branch`
- `overshoots more the lower the damping ratio, and not at all past critical`
- `is monotone when critically damped or overdamped`
- `round-trips and defaults mass`
