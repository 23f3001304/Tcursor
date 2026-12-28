# src/editor/inspectors/sound/MusicInspector.tsx

The page of picked music.

## MusicPage

```ts
export interface MusicPage extends ItemProps {
  sound: SoundItem;
  // The moment under the playhead.
  now: () => number;
  onRemove: () => void;
}
```

What the page needs besides the usual.

## MusicInspector

```ts
export function MusicInspector({ sound, ids, room, onApply, now, onRemove }: MusicPage)
```

Style, volume, mute, pace, key, another take, a hit on the moment under the playhead, whether it goes with the whole video, fades and times. Setting a time ends "Whole video".

`sound.test.tsx` covers both pages.
