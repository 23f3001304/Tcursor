# src-tauri/src/asr/commands.rs

What the Captions panel needs: which models exist and whether they are on disk, and the pass that writes the captions. Models are downloaded like everything else that is optional (`packs/desk.md`).

## ModelDto

```rust
pub struct ModelDto { pub id: &'static str, pub label: &'static str, pub bytes: u64, pub installed: bool, pub multilingual: bool, pub pack: &'static str }
```

One row of `MODELS` as the frontend sees it. `pack` is its key on the page of the models, by which it is downloaded. Mirrored by `WhisperModelDto` in `src/shared/ipc/asr.ts`.

## whisper_models

```rust
#[tauri::command] pub fn whisper_models() -> Vec<ModelDto>
```

Every model the app knows about, with whether its file is already on disk.

Sync and cheap - a four-row table walk plus one `exists()` per row - so there is no `spawn_blocking` hop. `installed` is re-resolved on every call rather than cached, which is what lets the panel simply call this again once a model has come instead of patching its own state.

## Progress

```rust
pub struct Progress { pub phase: String, pub pct: u32 }
```

The `asr-progress` payload. `phase` is `"decode"` while ffmpeg reads the WAV (brief) and then `"transcribe"` for the whisper run (where all the time goes), each counting 0 to 100 of its own. Two phases rather than one blended percentage because they are wildly different lengths: a single bar would sit at 2% for a second and then crawl, which reads as a stall.

## TRANSCRIBING

```rust
static TRANSCRIBING: OnceLock<Mutex<HashSet<String>>>
```

The folders that are being transcribed.

## listening

```rust
pub fn listening() -> bool
```

Whether captions are being written now. No model is taken away or moved then (`packs/desk.md`).

## transcribe_project

```rust
#[tauri::command] pub fn transcribe_project(folder: String, app: AppHandle)
```

Transcribe a project's own audio and write the result into its `edit.json`. Returns at once; the frontend awaits `asr-progress` and then exactly one of `asr-done` (the caption count, a `u32`) or `asr-error` (a message to show verbatim). The same event shape `preprocess_project` uses.

The pass, in order: resolve the style from `edit::seed::load_or_seed(&paths).settings.captions` and the model from `models::resolve_model`; refuse with a naming message when the model file is not downloaded yet; pick the source track (`audio::pick_source`, or "This recording has no audio to transcribe."); decode it (`audio::decode_16k_mono`); run whisper (`whisper::transcribe`); tokens to words (`words::words_from_tokens`); words onto the output clock (`audio::shift_words` with `audio::source_shift_ms`); words to caption lines (`group::group_words`); then `EditOp::SetCaptions` through `edit::commands::apply_edit_op`.

**Why the write goes through `apply_edit_op` (plan ADDED-8):** that command is where the doc lock's full dance already lives - precompute the seed inputs unlocked, take `edit::lock::doc_lock` ONCE, then seed-or-load and apply and save under it. Re-implementing that here would be a second copy of a lock protocol whose whole point is that there is one. As a result a transcription is one undoable step that cannot race any other writer, and no caption array ever crosses IPC in the other direction - the frontend re-fetches with `getEdit`.

**The in-flight set doubles as the cancel signal.** `TRANSCRIBING` holds the folders with a decode running. `start` takes the slot (a second request for the same folder is a silent no-op, not an error), `finish` releases it on every exit path including the error one, and the abort closure handed to `whisper::transcribe` is `|| !running(folder)` - so a future Cancel button is a command that removes the folder from the set, and `whisper.cpp` stops on its next step. Nothing else has to change for it.

### Used by

- `src/shared/ipc.ts` (`whisperModels`, `transcribeProject`) - the TypeScript bindings.
- `src-tauri/src/lib.rs` - both are registered in `generate_handler!`.

**Voice activity detection.** Every caption model brings whisper.cpp's small Silero model with it (`asr/models.md`, `VOICE`), and `run` passes it on as `AsrParams.vad_model` when it is there. With it, silence is never decoded, which is what stops base.en's invented "you" on quiet stretches; `whisper::drop_silent` remains as the fallback.
