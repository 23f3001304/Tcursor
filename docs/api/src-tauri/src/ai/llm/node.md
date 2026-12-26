# src-tauri/src/ai/llm/node.rs

A small JSON value that keeps its keys in the order they were written, used to build the schema that goes out as Ollama's `format`. `serde_json`'s own map sorts its keys, and the order matters: the server makes the model write keys in the schema's order, and `kind` has to come before everything that depends on it.

## Node

```rust
pub enum Node { Bool(bool), Num(u32), Str(String), List(Vec<Node>), Obj(Vec<(&'static str, Node)>) }
```

## typed

`{"type": name}`.

## one_of

A string that can only be one of `names`.

## object

```rust
pub fn object(needs: Vec<(&'static str, Node)>, may: Vec<(&'static str, Node)>) -> Node
```

An object with these keys and no others. `needs` are required and written first, then `may` in any combination.
