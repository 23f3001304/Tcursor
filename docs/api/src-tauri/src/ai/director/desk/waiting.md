# src-tauri/src/ai/director/desk/waiting.rs

A plan made by an AI outside the app waits in `ai-plan.json` beside the project until the user has looked at it.

## file

Its path.

## put

Writes a plan, whole or not at all: the editor may look at the same moment.

## get

The plan, or `None`. One that cannot be read counts as none.

## clear

Removes it. Keep and Discard both do.
