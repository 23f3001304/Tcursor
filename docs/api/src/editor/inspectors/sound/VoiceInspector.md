# src/editor/inspectors/sound/VoiceInspector.tsx

The page of something that was said.

## VoicePage

```tsx
export interface VoicePage extends ItemProps {
  sound: SoundItem;
  folder: string;
  run: (op: EditOp) => void;
  onRemove: () => void;
}
```

What the page needs.

## VoiceInspector

```tsx
export function VoiceInspector({ sound, ids, onApply, folder, run, onRemove }: VoicePage)
```

The text and its voice for one block, and volume, mute, fades and captions for all that are picked.

## Again

```tsx
function Again({ speech, folder, keep }: { speech: Speech; folder: string; keep: (s: Speech) => void })
```

The text, the voice, how and how fast. Nothing changes before "Say it again" is pressed, because at a service it costs money.
