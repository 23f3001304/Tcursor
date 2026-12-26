# src-tauri/src/ai/plan/ops/mod.rs

One item of the model's answer turned into `EditOp`s. `add` makes new things, `alter` changes and removes what is there, `patch` is the one place that writes an update op, `space` keeps blocks of one kind from overlapping. `plan::mapping` reads the answer and calls them.

## add

See `add.md`.

## alter

See `alter.md`.

## patch

See `patch.md`.

## space

See `space.md`.
