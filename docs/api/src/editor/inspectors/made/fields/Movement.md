# src/editor/inspectors/made/fields/Movement.tsx

How an effect comes and goes.

## comes

```tsx
export const comes = (m: Made): boolean
```

Whether it listens to how far in it is.

## steps

```tsx
export const steps = (m: Made): boolean
```

Whether showing fewer pictures a second would change anything.

## Movement

```tsx
export function Movement({ made, send }): JSX.Element
```

The seconds it takes to come and to go, the curve between, and the pictures a second.

### Behaviours

- `says how it comes and goes`
