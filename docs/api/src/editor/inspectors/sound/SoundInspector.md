# src/editor/inspectors/sound/SoundInspector.tsx

The page of a picked effect.

## SoundPage

```ts
export interface SoundPage extends ItemProps {
  sound: SoundItem;
  volume: number;
  playing: boolean;
  onRemove: () => void;
}
```

What the page needs besides the usual.

## SoundInspector

```ts
export function SoundInspector({ sound, ids, room, onApply, volume, playing, onRemove }: SoundPage)
```

Listen, another take, volume, strength, pitch, mute, fades, times and another effect in its place. The times never go beyond the longest time of the effect.
