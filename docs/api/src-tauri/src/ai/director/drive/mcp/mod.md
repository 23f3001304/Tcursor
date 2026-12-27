# src-tauri/src/ai/director/drive/mcp/mod.rs

`tcursor-scaffold.exe mcp`: a server for the user's own Claude. It speaks the Model Context Protocol over the pipes it was started with, opens no window, and ends when its client does.

## room

The tools behind it, and the open drafts. See `room.md`.

## rpc

The protocol. See `rpc.md`.

## Recents

The recordings the user opened in TCursor lately, and only those. A name from outside never becomes a path.

## agreed

Whether the user agreed to pictures being sent, from the same `ai.json` the app writes. Read each time, so a changed mind counts at once.

## all

The list.

## open

Opens one of them.

## serve

```rust
pub fn serve(input: impl BufRead, output: impl Write, shelf: Box<dyn Shelf>)
```

Answers line by line until the input ends.

## serve_stdio

The same on the real pipes. `platform::own_stdio` takes them away from the rest of the program first: one stray `println!` would break the protocol.

## add_line

```rust
pub fn add_line() -> String
```

What the user pastes into a terminal to give their Claude this server.
