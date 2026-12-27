# src-tauri/src/ai/director/drive/mcp/rpc.rs

The protocol, by hand: JSON-RPC, one message a line.

## VERSION

The version of today. It has no handshake; every request says which version it speaks.

## OLDER

The versions that began with a handshake. A client that speaks one of them is answered in it.

## META_VERSION

Where a request says its version.

## META_ABLE

Where it says what it can do.

## META_SERVER

Where an answer says who gives it.

## REMEMBER_MS

How long a client may remember the list of tools. It only changes with a new TCursor.

## ABOUT

What the server is for, for the AI.

## Wrong

An error of the protocol: a number, words, and data.

## wrong

One without data.

## server

Our name and version.

## is_new

Whether a request speaks today's version. One that names a version we do not know is refused with the list of those we do.

## told

The answer of a tool in the shape of the protocol.

## hello

The answer to the handshake of an older client.

## result

The answer to one method.

## answer

```rust
pub fn answer(line: &str, room: &mut Room) -> Option<String>
```

The answer to one line, or `None` for a message that wants none.

## refuse

An error as a message.
