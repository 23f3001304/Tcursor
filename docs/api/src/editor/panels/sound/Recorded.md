# src/editor/panels/sound/Recorded.tsx

The top of the Sound page: the sounds that were recorded.

## Recorded

```ts
export function Recorded({ settings, mic, system, onChange, }: { settings: EditDoc["settings"]; mic: boolean; system: boolean; onChange: (next: EditDoc["settings"]) => void; })
```

One volume slider (0 to 150%) per sound the recording has. Under Fine-tune, open by default, the voice timing shift and "Reset sound".
