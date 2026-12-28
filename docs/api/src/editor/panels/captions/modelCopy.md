# src/editor/panels/captions/modelCopy.ts

Every word the Captions panel's transcribe card says, and the one state machine behind its primary button. Pure and React-free on purpose: the copy is pinned by `modelCopy.test.ts` rather than read off a screenshot, and `TranscribeCard.tsx` renders what this file decides without deciding anything itself.

## Phase

```ts
export type Phase = "idle" | "downloading" | "decoding" | "transcribing"
```

Where a run is. `"downloading"` is the model on its way (`src/editor/hooks/models/models.md`), not the transcription; `"decoding"` and `"transcribing"` are the two phases `asr-progress` reports (`decode` then `transcribe`). `useTranscribe` owns the value; this file only reads it.
