# src-tauri/src/ai/director/drive/mcp/room.rs

The tools as the server offers them: the ones of the director, each with the draft it works on unless it needs no recording, and two more to find and open a recording.

## MOST_DRAFTS

The most open drafts. Each one holds a renderer and its films.

## Recording

A name, a folder and a length.

## Shelf

```rust
pub trait Shelf {
    fn agreed(&self) -> bool;
    fn all(&self) -> Vec<Recording>;
    fn open(&self, folder: &str) -> Result<Workspace, AiError>;
}
```

Where recordings come from. A trait, so that the server can be tested without any.

## Draft

An open recording under a name such as `draft-1`. *Why a name and not "the open one":* the protocol keeps no state between two requests, and a client may work on two recordings.

## Room

The shelf and the open drafts.

## NOT_AGREED

What the AI is told to say to the user when they have not agreed.

## LIST

The name of the tool that lists recordings.

## OPEN

The name of the tool that opens one.

## listed

One of the director's tools, with the field `draft` added when it works on a recording.

## tools

All of them.

## new

An empty room.

## list

The names and lengths.

## open

Opens a recording and gives back its draft, the guide and the facts. *Why the guide comes here:* a client shows the instructions of a server only in part, and this way the AI has them when it needs them.

## call

```rust
pub fn call(&mut self, name: &str, given: &Value) -> Option<Reply>
```

Runs a tool. `None` when there is no such tool.

### Behaviors

- Neither names nor pictures of recordings go out before the user agreed.
- `finish` writes the plan beside the project (`desk::waiting`) and closes the draft. The user may keep the steps at any moment, and going on with the draft would hand them the same steps a second time.
