# src/shared/sound/sound.fixture.ts

Sounds for tests.

## sound

```ts
export const sound = (id: string, kind: string, start_ms: number, end_ms: number, over: Partial<SoundItem> = {}): SoundItem
```

An effect with its usual values.

## music

```ts
export const music = (id: string, start_ms: number, end_ms: number, over: Partial<SoundItem> = {})
```

Music in the warm style.
