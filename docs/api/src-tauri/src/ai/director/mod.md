# src-tauri/src/ai/director/mod.rs

MODULE OVERVIEW: the AI director. It edits a recording the way a person would: look at it, change a draft, look again, correct, and hand over a plan. The saved project never changes until the user keeps that plan.

The parts, from the inside out:

- `draft` holds the draft edit, the steps made on it, the one clock, and the way to repeat the steps on the real edit.
- `eyes` turns a moment of the recording or of the draft into a picture.
- `ops` is the short list of edits the AI may ask for, with their fields, and the way from each to the app's own `EditOp`s.
- `library` is the design library: forms, layouts, treatments and movements to look up and mix.
- `tools` are the tools, defined once for every AI.
- `check` finds what usually goes wrong in an edit.
- `prompt` is what the director knows about directing.
- `drive` lets an AI use the tools: Claude with the user's key, any Claude through MCP, and Claude Code for development.
- `desk` is the side of the user: which AI, the key, running, stopping and keeping.

The small plan of `ai::run` stays beside it for Ollama. A small local model cannot work through a loop of tools.

## board

The storyboard. See `ai/director/board/mod.md`.

## check

See `ai/director/check/mod.md`.

## desk

See `ai/director/desk/choice.md`, `run.md`, `waiting.md` and `commands.md`.

## draft

See `ai/director/draft/workspace.md` first.

## drive

See `ai/director/drive/mod.md`.

## eyes

See `ai/director/eyes/mod.md`.

## library

See `ai/director/library/mod.md`.

## ops

See `ai/director/ops/kinds.md` and `table.md`.

## prompt

See `ai/director/prompt/mod.md`.

## tools

See `ai/director/tools/mod.md`.

## fixture

Test only. A made-up recording and eyes without films.
