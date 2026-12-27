# src-tauri/src/ai/director/drive/mod.rs

How an AI gets to use the tools.

## claude

Claude with the user's own key. See `claude/mod.md`.

## cli

Claude Code, for development. See `cli.md`.

## mcp

The server for any Claude the user already has. See `mcp/mod.md`.

## Job

```rust
pub struct Job<'a> { pub ask; pub ws: &'a mut Workspace; pub tell: &'a dyn Fn(&str); pub stop: &'a AtomicBool }
```

One request on its way. `tell` takes a line for the user, `stop` is their Stop button.

## stopped

Whether the user pressed Stop.

## Driver

```rust
pub trait Driver { fn direct(&self, job: &mut Job) -> Result<(), AiError>; }
```

Works on the draft until it is ready. What it made is in the workspace afterwards, also when it ends with an error.
