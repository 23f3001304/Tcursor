# src-tauri/src/ai/director/prompt/mod.rs

What the director knows about directing. The words are in five files beside this one, so that they can be read and changed like any text: `role.md` (how to work), `timeline.md` (the clock and the ops), `taste.md` (what makes a video good), `effects.md` (which effect for what) and `recipes.md` (launch video, tutorial, short upright clip, tidying up).

A test makes sure that every tool and every effect named there exists.

## how

Guides for writing own text and effects, read on demand. See `how/mod.md`.

## WRAP_UP

What the AI is told near the end of its budget.

## guide

```rust
pub fn guide() -> &'static str
```

The five files as one text. It never changes while the app runs, so the service can keep it in its cache.

## opening

```rust
pub fn opening(ask: &AiAsk) -> String
```

The first message: what the user typed, where the playhead stands, and what is selected.
