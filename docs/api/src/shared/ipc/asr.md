# src/shared/ipc/asr.ts

The speech-to-text surface of the IPC client: the Whisper model catalogue (`whisperModels`) and the transcribe run (`transcribeProject`) with its progress event. Split back out of `ipc.ts`; `ipc.ts` re-exports it, so `from "../shared/ipc"` keeps working everywhere.

## WhisperModelDto

```ts
export interface WhisperModelDto { id: string; label: string; bytes: number; installed: boolean; multilingual: boolean; pack: ModelKey }
```

One Whisper model the app knows about, mirrors Rust `asr::commands::ModelDto`. `bytes` is the exact size and is shown before a download starts. `multilingual` says whether it can tell languages apart. `pack` is its key where models are downloaded (`models.md`).

## whisperModels

```ts
export const whisperModels: () => Promise<WhisperModelDto[]>
```

Every model in the Rust table, with `installed` resolved from the file on disk right now. Cheap enough to call whenever the Captions panel opens or a download finishes - re-fetching is the intended way to refresh `installed`, rather than patching local state from the event.

## transcribeProject

```ts
export const transcribeProject: (folder: string) => Promise<void>
```

Starts transcription on the backend and returns at once. Progress arrives as `asr-progress` and ends with exactly one `asr-done` (the caption count) or `asr-error`. The captions are written into `edit.json` by Rust itself, under `edit::lock::doc_lock` (ADDED-8: nothing ships a caption array back over IPC), so the caller re-fetches the doc rather than patching it - `useTranscribe`'s `onDone`, which `CaptionsPanel` wires to `Editor.tsx`'s `reloadDoc`.

Asking twice for a folder already in flight is a no-op on the backend, so a double-click is harmless.

## AsrProgress

```ts
export interface AsrProgress { phase: "decode" | "transcribe"; pct: number }
```

The `asr-progress` payload. `decode` is the ffmpeg pass that turns the recording's own WAV into 16 kHz mono f32; `transcribe` is whisper.cpp itself, reporting through its progress callback. `useTranscribe` maps the two onto its `"decoding"` / `"transcribing"` phases, which is what the transcribe card's button label and bar read.
