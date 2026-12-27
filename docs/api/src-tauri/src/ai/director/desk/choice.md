# src-tauri/src/ai/director/desk/choice.rs

The choice of the AI, in `ai.json` beside `config.json`. It never holds the key.

## Way

`Key` (Claude with the user's own key), `Own` (their own Claude through the MCP server), `Local` (Ollama) or `Cli` (Claude Code, for development).

## Choice

The way, the model, whether the user agreed to pictures being sent, and whether this is a developer's computer. The last one is only ever written by hand.

## Change

What the interface may change. Everything else stays.

## put_right

A model that is not on offer becomes the first one. `Cli` without `developer` becomes `Key`.

## with

A choice after a change.

## load_from

Reads the file. A missing or broken one gives the first choice, in which nobody has agreed to anything.

## save_to

Writes it whole or not at all.

## path

Where it is.
