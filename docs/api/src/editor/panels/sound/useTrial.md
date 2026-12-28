# src/editor/panels/sound/useTrial.ts

Listening to a sound before it is added.

## Heard

```ts
export interface Heard {
  key: string;
  secs?: number;
}
```

The card that is heard. `secs` is missing while the sound is still being made.

## Trial

```ts
export type Trial = Sound | { voice: string };
```

A sound, or a voice that says a sentence.

## bytesOf

```ts
const bytesOf = (t: Trial) => ("voice" in t ? voiceSample(t.voice) : trySound(t));
```

The bytes of one.

## Trials

```ts
export interface Trials {
  now: Heard | null;
  // Plays it, or stops it when it is the one being heard.
  press: (key: string, trial: Trial) => void;
  stop: () => void;
}
```

What a page can do with it.

## useTrial

```ts
export function useTrial(volume: number, running: boolean): Trials
```

One sound at a time. It stops when the film starts, and what was made once is kept until the page is left.
