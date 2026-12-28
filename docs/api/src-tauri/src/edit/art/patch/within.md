# src-tauri/src/edit/art/patch/within.rs

The `parts` of a change.

- A list takes the place of all parts.
- An object has one entry for each id. An object there is laid over that part, wherever it lies. `null` takes the part and what is inside of it away. A new id with a `kind` adds a part, at the top level or, with `in`, at the end of that group. For a part that exists, `in` moves it to the top of that group.
- `null` for `parts` takes all of them away.

`parts` inside of an entry is applied to that group in the same way.

## full

```rust
fn full() -> &'static Value
```

`part.json`, an example with every key a part may have. A new field of `Part` must be added there.

## inner

```rust
fn inner(part: &mut Value, change: &Value) -> Result<(), String>
```

Changes the drawing of a `graphic` part like any other drawing. When the change has `like`, the ready-made one loses its ground and its style, unless the change says its own: it then lies on the drawing around it and wears its colours. What is wrong is said with the id of the part.

## inners

```rust
fn inners(part: &mut Value) -> Result<(), String>
```

The same for a part that is written whole, and for all parts in it.

## known

```rust
fn known(part: &Value, way: &str) -> Result<(), String>
```

Refuses unknown keys, with the place of the key, such as `parts[0].colour`.

## find

The part with an id, at any depth.

## without

Takes the part with an id away. False when there is none.

## list

The value as a list, made into an empty one when it is none.

## ids

All ids, for the messages.

## moved

```rust
fn moved(on: &mut Value, id: &str, group: &str) -> Result<(), String>
```

Takes a part out of where it is and puts it into a group. A part that lies in that group already stays where it is. A group cannot be moved into itself. Its place keeps its numbers, which now count from the new group.

## one

```rust
fn one(on: &mut Value, id: &str, change: &Value) -> Result<(), String>
```

One entry of the object form.

## parts

```rust
pub fn parts(on: &mut Value, with: &Value) -> Result<(), String>
```

Applies a `parts` change to a drawing or a group.
