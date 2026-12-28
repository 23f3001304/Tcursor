# src/shared/sound/catalog.ts

The list of effects and styles of music. It is the same file that the engine reads (`src-tauri/src/sound/catalog.json`).

## SoundGroup

```ts
export type SoundGroup = "move" | "hit" | "touch" | "sign" | "paper" | "broken" | "room";
```

The groups the page shows them in.

## SoundEntry

```ts
export interface SoundEntry extends Named {
  group: SoundGroup;
  say: string;
  secs: number;
  least: number;
  most: number;
  hit: number;
  fills?: boolean;
  wave: string;
}
```

One effect. `hit` is the place of the strongest moment, from 0 to 1. `fills` means that it lasts as long as its block. `wave` is how high it stands in each of 32 stretches, from 0 to 9.

## MusicStyle

```ts
export interface MusicStyle extends Named {
  say: string;
  bpm: number;
  wave: string;
}
```

One style of music and its usual pace.

## SOUND_GROUPS

```ts
export const SOUND_GROUPS: readonly Catalog["groups"][number][] = all.groups;
```

The groups in the order of the page.

## SOUNDS

```ts
export const SOUNDS: readonly SoundEntry[] = all.effects;
```

Every effect.

## STYLES

```ts
export const STYLES: readonly MusicStyle[] = all.styles;
```

Every style.

## soundOf

```ts
export const soundOf = (key: string): SoundEntry | undefined => SOUNDS.find((e) => e.key === key);
```

The effect with this key.

## styleOf

```ts
export const styleOf = (key: string | undefined): MusicStyle | undefined => STYLES.find((s) => s.key === key);
```

The style with this key.

## soundsIn

```ts
export const soundsIn = (group: SoundGroup): SoundEntry[] => SOUNDS.filter((e) => e.group === group);
```

The effects of one group.

## isMusic

```ts
export const isMusic = (s: SoundItem): boolean => s.kind === MUSIC;
```

Music has the kind `music`.

## isSpeech

```ts
export const isSpeech = (s: SoundItem): boolean => s.kind === SPEECH;
```

Something that was said has the kind `speech`.

## SoundKind

```ts
export type SoundKind = "sound" | "music" | "voice";
```

What the timeline tells apart.

## soundKind

```ts
export const soundKind = (s: SoundItem): SoundKind =>
  isMusic(s) ? "music" : isSpeech(s) ? "voice" : "sound";
```

Which of them a sound is.

## soundName

```ts
export const soundName = (s: SoundItem): string => …
```

The name shown for it. One that this version does not know is "Sound".
