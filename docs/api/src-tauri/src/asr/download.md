# src-tauri/src/asr/download.rs

Fetches a Whisper model through `process/fetch.rs`, which resumes, tries again, and gives a file its name only when size and SHA-256 are right.

## whole

```rust
fn whole(target: &std::path::Path, spec: &ModelSpec) -> bool
```

Whether a model that is there is still what it should be. A damaged one is deleted, so that it is fetched again instead of failing inside whisper.cpp.

## download_model

```rust
pub fn download_model(
    spec: &ModelSpec,
    on_progress: &dyn Fn(u64, u64),
    cancel: &dyn Fn() -> bool,
) -> Result<PathBuf, String>
```

Fetches `spec` into `model_dir()` and answers with its path. It blocks; the caller owns the thread. A model that is there and whole is not fetched again.

### Behaviours

- `a_model_that_was_damaged_is_thrown_away_and_a_whole_one_stays`

### Used by

- `src-tauri/src/asr/commands.rs` (`download_whisper_model`).
