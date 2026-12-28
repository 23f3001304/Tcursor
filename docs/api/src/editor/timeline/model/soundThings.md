# src/editor/timeline/model/soundThings.ts

The effects and the styles of music as things to add.

## soundThing

```ts
export const soundThing = (e: SoundEntry): Thing
```

An effect with its usual length.

## musicThing

```ts
export const musicThing = (s: MusicStyle): Thing
```

A style of music. It becomes as long as the free stretch it lands on.

## MUSIC_THINGS

```ts
export const MUSIC_THINGS: readonly Thing[] = STYLES.map(musicThing);
```

One for every style.

## SOUND_THINGS

```ts
export const SOUND_THINGS: readonly Thing[] = SOUNDS.map(soundThing);
```

One for every effect.

## thingsIn

```ts
export const thingsIn = (group: SoundGroup): Thing[] => soundsIn(group).map(soundThing);
```

The effects of one group.
