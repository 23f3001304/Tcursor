# src/editor/panels/sound/say/VoiceList.tsx

Everybody who can speak.

## about

```tsx
const about = (v: Voice): string =>
  [v.about, v.language && tongues.of(v.language)].filter(Boolean).join(", ");
```

What a voice is like, with its language in words.

## VoiceList

```tsx
export function VoiceList({ voices, value, onChange, trials, }: { voices: readonly Voice[]; value: string; onChange: (name: string) => void; trials: Trials; })
```

One row for each: a play button that says a short sentence, and the name that picks the voice.
