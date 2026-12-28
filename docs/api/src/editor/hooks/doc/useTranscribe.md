# src/editor/hooks/doc/useTranscribe.ts

Everything the Captions panel needs from Rust: the model table, the model when it is missing, and the writing itself.

## Transcribe

```ts
export interface Transcribe { models: WhisperModelDto[]; phase: Phase; pct: number; error: string | null; transcribe: () => void; write: (id: string) => void }
```

`pct` is 0 to 100 for whatever `phase` names and means nothing at rest. `error` is the message as it came, never reworded.

## useTranscribe

```ts
export function useTranscribe(folder: string, onDone?: () => void): Transcribe
```

`write` downloads the model first when it is not there (`models/models.md`) and writes the captions when it has come. It watches the same queue as the page of the models, so a stop or an error there ends the waiting here. `transcribe` writes at once.

| event | effect |
| --- | --- |
| `asr-progress` | phase `decoding` or `transcribing`, `pct` clamped |
| `asr-done` | phase `idle`, then `onDone()` |
| `asr-error` | phase `idle`, message kept |

The events are listened to once, before anything can start. `onDone` is held in a ref, because the panel makes it anew on every render. The phase is set before the call, so that the button cannot be pressed twice.

### Used by

- `src/editor/panels/captions/CaptionsPanel.tsx`.
