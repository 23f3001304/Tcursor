# src-tauri/src/objects/engine/ort/more.rs

Lets a model give back more than its file says: what it works out on the way.

A model is one protobuf message. Two messages, one behind the other, are read as one with the lists of both. So a few bytes behind the file add nodes and outputs, and the file itself stays as it was fetched and checked.

## Node

```rust
pub struct Node<'a> { pub does: &'a str, pub takes: &'a [&'a str], pub gives: &'a str, pub with: Option<(&'a str, u8)> }
```

One step of the model: what it does, what it takes, what it gives, and at most one setting.

## number

```rust
fn number(field: u8, v: u8) -> Vec<u8>
```

A field that is a small number.

## part

```rust
fn part(field: u8, bytes: &[u8]) -> Vec<u8>
```

A field that is a text or a message.

## Node::bytes

```rust
fn bytes(&self) -> Vec<u8>
```

The step as a message.

## more

```rust
pub fn more(nodes: &[Node], gives: &[&str]) -> Vec<u8>
```

What has to stand behind the file. All of `gives` are numbers of 32 bits.
