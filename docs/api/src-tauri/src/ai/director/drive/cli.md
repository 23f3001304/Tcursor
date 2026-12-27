# src-tauri/src/ai/director/drive/cli.rs

Claude Code on this computer, driven through our own MCP server. It is for trying the director out without a key. The interface offers it only when `"developer": true` was written into `ai.json` by hand.

## PREFIX

How Claude Code names the tools of our server.

## MOST_TURNS

Its limit of rounds.

## ClaudeCode

The project and the model.

## config

The MCP server it is given: this program with `mcp`.

## doing

```rust
pub fn doing(line: &str) -> Vec<String>
```

The plain words for one line of its output, when that line calls one of our tools. The same words the Claude driver gives.

## new

Nothing starts yet.

## command

It gets our tools and none of its own: no shell, no files, and nothing of the user's settings.

## start

Starts it, by either of the two names it is installed under.

## talk

Gives it the request and passes on what it does.

## direct

Its own server leaves the plan in `ai-plan.json`, which is taken over into this workspace and removed.
