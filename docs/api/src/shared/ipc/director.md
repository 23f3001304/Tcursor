# src/shared/ipc/director.ts

The calls and shapes of the AI director. The Rust side is `ai/director/desk/commands.rs`.

## AiWay

Which AI answers: `key` (Claude with the user's own key), `own` (their own Claude through our MCP server), `local` (Ollama), or `cli` (Claude Code, for development).

## AiStatus

What the interface knows about the AI. `key` only says whether a key is stored; the key itself never comes here. `mcp_line` is what the user pastes into a terminal to connect their own Claude.

## StepBlockKind

The kinds of blocks a step can make. They are Rust's `BlockKind`.

## StepBlock

A block a step made in the draft, in milliseconds of the recording.

## PlanStep

One step. `why` is the reason in the user's words, `what` counts what is in it. `acts` is only handed back when the plan is kept; nothing here reads it.

## DirectorPlan

The steps, the AI's closing words, and the pages of its storyboard if it drew one.

## directorStatus

The present state.

## directorChoose

Changes the way, the model, or whether the user agreed.

## directorSetKey

Stores the key with Windows. An empty one takes the stored one away.

## directorRun

Runs a request. It rejects with an `AiError`.

## directorStop

Ends the run of a recording. What was ready still arrives as the answer of `directorRun`.

## directorKeep

Keeps the plan without the steps in `off`. Gives back the new edit, and the reasons of the steps that no longer fit.

## directorWaiting

A plan the user's own Claude left beside the project.

## directorDropWaiting

Removes that one.

## onDirectorNow

Hears each line of what a running director does.

## onDirectorSketch

Hears the pages of the storyboard each time a running director draws it.
