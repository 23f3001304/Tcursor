# src/editor/inspectors/free/model/motion/pose.ts

What a letter can be away from its place, and how that is said.

## Unit

```ts
export type Unit = "letters" | "turns" | "share" | "signed" | "weight" | "width";
```

## PoseNumber

```ts
export type PoseNumber = Exclude<keyof Pose, "tone" | "slot">;
```

## PoseKey

```ts
export type PoseKey = keyof Pose;
```

## PoseField

```ts
export interface PoseField {
  key: PoseNumber;
  label: string;
  unit: Unit;
  min: number;
  max: number;
  first: number;
}
```

## POSE_FIELDS

```ts
export const POSE_FIELDS: readonly PoseField[]
```

Everything that can be added to a step, in the order of the list. The last one is the room it takes in its line.

## STEP_OF

```ts
export const STEP_OF: Record<Unit, number>
```

## sayUnit

```ts
export function sayUnit(unit: Unit, v: number): string
```

A value as the sliders show it. Distances are parts of the height of a letter.

## isAt

```ts
export const isAt = (pose: Partial<Pose>, key: PoseKey): boolean
```

## isRest

```ts
export const isRest = (pose: Partial<Pose>): boolean
```

## sayPose

```ts
export function sayPose(pose: Partial<Pose>, way: Way): string
```

What the movement looks like in up to three short parts: "Rises, fades in".

## withPose

```ts
export function withPose(pose: Partial<Pose>, change: Partial<Pose>, without?: PoseKey): Partial<Pose>
```

## UNIT_OF

```ts
export const UNIT_OF: Record<What, Unit>
```

## MOST_OF

```ts
export const MOST_OF: Record<Unit, number>
```

How far a loop can go.

### Behaviours

- `tells the first step by what the text comes from, the others by where they go`
- `says a letter comes out of its line, and shortens a long list`
