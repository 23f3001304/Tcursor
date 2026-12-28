# src/editor/inspectors/sound/soundModel.ts

The values that the pages of sounds share.

## USUAL

```ts
export const USUAL = { gain: 1, strength: 0.6, pitch: 0 } as const;
```

What a sound has when nothing is written.

## MOST_GAIN

```ts
export const MOST_GAIN = 2;
```

The loudest that the slider offers.

## loudText

```ts
export const loudText = (v: number): string => (v > 0 ? `${Math.round(v)}%` : "Off");
```

A volume in words.

## pitchText

```ts
export const pitchText = (v: number): string
```

Half tones in words.

## STYLE_KEY

```ts
export const STYLE_KEY = "style";
```

Stands for "the style chooses".

## KEYS

```ts
export const KEYS = ..;
```

That one and the 24 keys.

## trialOf

```ts
export const trialOf = (s: SoundItem): Trial
```

The sound of a block by itself, as it is in the film.

## longest

```ts
export const longest = (s: SoundItem): number => Math.round((soundOf(s.kind)?.most ?? 0) * 1000);
```

The longest time of this effect in ms.
