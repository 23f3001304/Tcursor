# src-tauri/src/ai/director/tools/objects.rs

`find_object` and `list_objects`: how the AI marks one thing of the recording.

## FIND_OBJECT

```rust
pub const FIND_OBJECT: Tool = Tool
```

Marks a thing by a box, by words that stand on it, or by points on it, and shows it lit. With an id it is another try for an object that is there. When one point has found a card, the answer says how to find one thing on it.

## LIST_OBJECTS

```rust
pub const LIST_OBJECTS: Tool = Tool
```

All objects with what is for them, or one of them with its picture.

## by_words

```rust
fn by_words(w: &mut Workspace, ms: u32, words: &str) -> Result<[f32; 4], String>
```

The smallest surface that these words stand on, or the words themselves.

## told

```rust
fn told(w: &mut Workspace, a: &Args) -> Result<Object, String>
```

The object as the AI has described it. A box stays a box; points and `outline` need a model; the camera alone means the person. A moment in a scene is refused, because nothing was recorded there.

## way

```rust
fn way(o: &Object) -> String
```

An object in words.

## shown

```rust
fn shown(w: &mut Workspace, g: &Glimpse, reply: &mut Reply) -> Result<(), String>
```

Adds the picture, unless the AI has looked too often.

## find

```rust
fn find(w: &mut Workspace, a: &Args) -> Result<Reply, String>
```

Finds it at its moment, adds it to the draft, and begins to follow it.

## line

```rust
fn line(w: &Workspace, o: &Object) -> String
```

One object with its time and the blocks that use it.

## list

```rust
fn list(w: &mut Workspace, a: &Args) -> Result<Reply, String>
```

Runs `list_objects`.
