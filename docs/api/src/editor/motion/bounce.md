# src/editor/motion/bounce.ts

A spring as one number. A spring has three (stiffness, damping, mass), but its curve is stretched to the length of the movement, so only the ratio between them changes what is seen. That ratio is the Bounce slider.

## bounceOf

```ts
export function bounceOf([stiffness, damping, mass]: readonly [number, number, number]): number
```

0 for a spring that settles without going past its target, 1 for the loosest one the slider offers (5% of critical damping).

## springWith

```ts
export const springWith = (bounce: number): string
```

The `spring(...)` string for that number. Stiffness is always 140, the value of the Bouncy preset.
