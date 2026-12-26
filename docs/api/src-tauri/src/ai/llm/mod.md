# src-tauri/src/ai/llm/mod.rs

The AI director's model side: the Ollama HTTP client, the system prompt it sends, the size of the window it asks for, and the check of what a model can do. Split out of the old `ai/backend/` (2026-09-15, the first step of the M4 plan) so the perception and plan halves of the director can grow in their own folders.

## budget

Submodule (`ai/llm/budget.rs`). How large a window a request needs. Full per-symbol docs in `ai/llm/budget.md`.

## node

Submodule (`ai/llm/node.rs`). JSON that keeps its keys in order, for the schema. Full per-symbol docs in `ai/llm/node.md`.

## ollama

Submodule (`ai/llm/ollama.rs`). The blocking Ollama client: model listing and chat, with or without images. Full per-symbol docs in `ai/llm/ollama.md`.

## prompt

Submodule (`ai/llm/prompt.rs`). The director's system prompt, with or without a request, with or without pictures. Full per-symbol docs in `ai/llm/prompt.md`.

## vision

Submodule (`ai/llm/vision.rs`). What an installed model can do (see, think), cached per model. Full per-symbol docs in `ai/llm/vision.md`.
