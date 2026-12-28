# src-tauri/src/asr/models.rs

The Whisper models the app knows, each with the files it is made of. How they get onto the computer is not decided here (`packs/mod.md`).

## ModelSpec

```rust
pub struct ModelSpec { pub id: &'static str, pub label: &'static str, pub multilingual: bool, pub pack: &'static Pack }
```

One row of the table: the id that is kept in `CaptionStyle.model` (`"base.en"`), the text of the picker, whether it can tell languages apart, which `language: "auto"` requires, and its files. The model itself is the first of them.

## VOICE

```rust
const VOICE: File
```

The Silero model that tells speech from silence, 885 KB. Every pack has it, and it is there once.

## TINY_EN

```rust
pub static TINY_EN: Pack
```

English, the quickest.

## BASE_EN

```rust
pub static BASE_EN: Pack
```

English, the usual one.

## SMALL_EN

```rust
pub static SMALL_EN: Pack
```

English, the most exact.

## BASE

```rust
pub static BASE: Pack
```

Many languages.

## MODELS

```rust
pub static MODELS: [ModelSpec; 4]
```

`tiny.en`, `base.en` (the default), `small.en` and `base` (many languages). A half model does not announce itself: whisper.cpp reads it and writes nonsense or ends the program. That is why size and hash are fixed.

## vad_path

```rust
pub fn vad_path() -> Option<PathBuf>
```

The model that tells speech from silence, when it is there.

## find

```rust
pub fn find(id: &str) -> Option<&'static ModelSpec>
```

Look up a row by id. `None` for anything not in the table - a hand-edited settings file, or a project saved by a newer build. `VOICE` is not in the table, so it can never be picked as a caption model.

## model_path

```rust
pub fn model_path(id: &str) -> PathBuf
```

Where the file for `id` would be. Returns a path ending in `unknown.bin` for an unknown id rather than an `Option`, because every caller either already validated the id or is only asking `exists()`.

## is_installed

```rust
pub fn is_installed(id: &str) -> bool
```

Whether the file of a known model is there with its full length. An unknown id is never installed.

## resolve_model

```rust
pub fn resolve_model(style: &CaptionStyle) -> Result<&'static ModelSpec, String>
```

The model a transcription should actually use, or a message the panel shows verbatim. Two ways to fail, both of which say what to do next:

- an id that is not in the table (`"Unknown caption model ... Pick one from the Captions panel."`);
- `language: "auto"` against an English-only model, which names the multilingual model to switch to.

*Why an error rather than a quiet fallback:* falling back to `base.en` when the user asked for automatic language detection would transcribe a French recording into plausible-looking English nonsense, and the user would have no way to tell that their setting had been ignored. The failure has to be visible before the transcription runs, not discovered in the caption track afterwards.

### Behaviors

- `auto_language_needs_a_multilingual_model_and_says_so` - `auto` + `base.en` is an error whose message names the multilingual model by the LABEL the picker shows (`"Base (multilingual)"`, read out of the table rather than spelled twice); `auto` + `base` resolves; the default style resolves to `base.en`. It asserts against the label rather than the id because the label is the only name the user can act on - the id never appears in the UI.
- `an_unknown_model_id_is_an_error_not_a_silent_default` - `"medium.en"` (a real Whisper model this table deliberately does not carry) is rejected.

### Used by

- `src-tauri/src/asr/commands.rs` and `src-tauri/src/packs/mod.rs`.
