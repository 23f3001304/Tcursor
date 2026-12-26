# src-tauri/src/ai/context/mod.rs

What the model is told about: the recording (`take`, `moments`, `thin`) and the edits already made to it (`items`). Everything here is on the document's own clock. Nothing here knows about a model or a prompt.

## items

The edits already in the document, each with a short handle the model can refer to. See `items.md`.

## moments

What happens in the recording: clicks, typing, speech, quiet. See `moments.md`.

## take

The recording as loaded from disk, plus the document. See `take.md`.

## thin

Making a long recording fit without leaving its end out. See `thin.md`.
