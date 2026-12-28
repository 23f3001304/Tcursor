# src/editor/timeline/menus/filmItems.ts

What the right click menu of an empty place on the film offers.

## quietAll

```ts
export function quietAll(p: ShellProps): MenuItem[]
```

"Cut all quiet parts", with how long they are together. Nothing when there are none. The microphone and the computer's sound offer it too.

## edgeItem

"Start the video here" or "End the video here". Nothing once the film is split into clips.

## filmItems

```ts
export function filmItems(p: ShellProps, t: number, add: MenuItem): MenuItem[]
```

Add something, an effect, a graphic, a sound, a change-over when a join is near, a scene, split, cut, speed, the quiet parts, and the two ends of the video. Near a quiet part (within 300 ms) cut and speed use that part; otherwise 4 seconds from `t`.

"Add a scene here" puts four seconds without a recording in front of the place.
