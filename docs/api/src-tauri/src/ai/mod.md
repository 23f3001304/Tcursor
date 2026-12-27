# src-tauri/src/ai/mod.rs

MODULE OVERVIEW: the AI director pipeline. It turns the raw artifacts of a recording into something a local model can reason about, asks that model what to change, and returns a list of PROPOSALS the user reviews - it applies nothing itself.

Two drivers live here. The big one is `director` (Claude): it works on a draft with tools until it is satisfied. The small one, described below, asks a local model once.

Two ways in: look over the whole recording, or do what the user asked in their own words.

The flow is a straight line. `context` loads the recording and lists what happens in it and what is already edited; `frames` picks the moments worth looking at and pulls a picture of each; `brief` puts the instructions, the recording and the request together at a size the model can hold; `llm` makes the one HTTP call; `plan` checks the answer and turns it into `EditOp`s that already exist; `run` sequences it, and `commands` wraps `run` behind Tauri IPC. Only `run`, `commands`, `context::take`, `frames::extract` and the `llm` client touch the outside world; everything else is pure.

The rule behind the design: the model names, the code decides. It answers with handles, times and sorts from lists it was given, and everything that can be computed (which items lie after ten seconds, where there is free space, what the op looks like) is computed here.

## brief

One request to the model, put together. See `ai/brief.md`.

## commands

Tauri IPC surface: `ai_propose` (the propose pass, applying nothing), `list_ollama_models` (name plus vision flag, for the engine picker) and `pick_model`. The one-shot `ai_autoedit` command that used to apply-and-save the whole plan in one call was removed (bug-sweep-2 Task 7g): it had no frontend caller and blind-saved onto a pre-network-call doc snapshot, silently discarding any edits made during the LLM call.

## context

Submodule folder (`ai/context/`): the recording and the present edit, as the model is told about them. See `ai/context/mod.md`.

## director

Submodule folder (`ai/director/`): the AI director, its tools, and the ways to Claude. See `ai/director/mod.md`.

## error

What can go wrong, in plain words and with a kind. See `ai/error.md`.

## frames

Submodule folder (`ai/frames/`): which moments of the recording get a frame, and the JPEG for each. See `ai/frames/mod.md`.

## llm

Submodule folder (`ai/llm/`): the Ollama client, the system prompt, the size of the window, and what a model can do. See `ai/llm/mod.md`.

## plan

Submodule folder (`ai/plan/`): the transcript, what the model may answer, the checked mapping onto `EditOp`s, and the fallback reasons. See `ai/plan/mod.md`.

## run

Submodule (`ai/run.rs`): the whole propose pass, blocking. Full per-symbol docs in `ai/run.md`.

## screen

What is on a recorded screen, and how to frame it. See `screen/mod.md`.

## canned_tests

Tests only. Answers a 12B model really gave to the requests in `live_tests.rs`, word for word, put through the same code and judged by the same checks. They show that a good answer still does what was asked after a change to the reading side, without a model. They cannot show that a changed prompt still gets good answers; only the live tests do. Every live request must have at least one here.

## live_tests

Tests only. Real requests to a real local model, ignored by default because they need Ollama and a chat model: `cargo test --lib ai::live_tests -- --ignored --nocapture`. Every request runs `TCURSOR_AI_RUNS` times (3) on a recording built by hand and passes only when it was right every time. `TCURSOR_AI_MODEL` names the model, `TCURSOR_AI_SHOW` prints the answers.
