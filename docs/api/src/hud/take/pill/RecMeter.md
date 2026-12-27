# src/hud/take/pill/RecMeter.tsx

The level slot of the pill: the voice wave, or the word Paused, in one box, so the change between them moves nothing else in the pill.

## RecMeter

```ts
export function RecMeter({ size, live, read, paused }: {
  size: { w: number; h: number }; live: boolean; read: () => { mic: number; sys: number }; paused: boolean;
}): JSX.Element
```

- `paused` wins: no level arrives while paused, and a flat wave would pretend to listen.
- `live` - reports are arriving from the capture. Without them the wave loses its colour, so a microphone that died
  never looks alive.
- `read` - the levels, read once a frame by `VoiceWave`. As props they would redraw the pill forty times a second.
- `size` - `meterSize` in `window/hudSize.ts`: the pill has a fixed width, and this is the room that is left.

### Used by

- `src/hud/take/pill/TakeBar.tsx`, only while a sound source is on.
