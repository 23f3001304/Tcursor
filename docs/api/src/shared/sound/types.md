# src/shared/sound/types.ts

The sounds of a film as the project keeps them, the twin of `src-tauri/src/edit/sound.rs`.

## MUSIC

```ts
export const MUSIC = "music";
```

The `kind` of a sound that is music.

## MusicPart

```ts
export type MusicPart = "intro" | "build" | "main" | "break" | "end";
```

What a stretch of the music does.

## Music

```ts
export interface Music {
  style: string;
  bpm?: number;
  key?: string;
  energy?: number[];
  parts?: { at_ms: number; part: MusicPart }[];
  hits?: number[];
}
```

How the music is written. What is missing is chosen by the style. Moments are those of the recording.

## SoundItem

```ts
export interface SoundItem {
  id: string;
  start_ms: number;
  end_ms: number;
  kind: string;
  gain?: number;
  fade_in_ms?: number;
  fade_out_ms?: number;
  muted?: boolean;
  pitch?: number;
  strength?: number;
  take?: number;
  whole?: boolean;
  layer: number;
  music?: Music;
  speech?: Speech;
}
```

One sound, an effect from the list or music. `gain` is 1 as it was made and at most 4, `strength` 0.6, `pitch` in half tones, and another `take` is the same sound made a little differently. `whole` keeps music on for all of the film. `speech` is what was said.

## MusicChange

```ts
export type MusicChange = { [K in keyof Music]?: Music[K] | null };
```

A field that is `null` is chosen by the style again.

## SoundChange

```ts
export interface SoundChange {
  kind?: string;
  start_ms?: number;
  end_ms?: number;
  gain?: number;
  fade_in_ms?: number;
  fade_out_ms?: number;
  muted?: boolean;
  pitch?: number;
  strength?: number;
  take?: number;
  whole?: boolean;
  layer?: number;
  music?: MusicChange;
  speech?: Speech;
}
```

What `add_sound` and `update_sound` take.

## SPEECH

```ts
export const SPEECH = "speech";
```

The `kind` of something that was said.

## Say

```ts
export interface Say {
  say: string;
  voice?: string;
  how?: string;
  pace?: number;
  language?: string;
}
```

A request: the text and, where it is not as usual, the voice, how it is said, the pace and the language.

## Speech

```ts
export interface Speech extends Say {
  file: string;
  ms: number;
  part?: [from: number, to: number];
  words: CaptionWord[];
  guessed?: boolean;
}
```

What was said, with the file and the time of every word in it.
