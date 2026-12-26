# src/hud/take/pill/RecMeter.tsx

The level slot of the pill: the voice wave, or the word Paused, in one box of a fixed width so the pill never changes size during a take.

## RecMeter

```ts
export function RecMeter({ live, read, paused }: {
  live: boolean; read: () => { mic: number; sys: number }; paused: boolean;
}): JSX.Element
```

- `paused` wins: no level arrives while paused, and a flat wave would pretend to listen.
- `live` - reports are arriving from the capture. Without them the wave loses its colour, so a microphone that died
  never looks alive.
- `read` - the levels, read once a frame by `VoiceWave`. As props they would redraw the pill forty times a second.

The size is `METER` in `window/hudSize.ts`, which the width of the window is added up from.

### Used by

- `src/hud/take/pill/TakeBar.tsx`, only while a sound source is on.
