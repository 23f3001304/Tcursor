# src/shared/brand/sunrise/glide.ts

## Glide

```ts
export interface Glide { follow(aim: Pose, dt: number): void; push(speed: number): void; pose(aim: Pose): Pose }
```

## glide

```ts
export function glide(from: Pose): Glide
```

Lets the height, the size and the time of day of the sun follow a pose on a spring, stretched a little by its speed. `push` gives it a knock. It steps at 240 Hz whatever the frame rate is, so it moves the same everywhere.
