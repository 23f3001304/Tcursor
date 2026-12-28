# src-tauri/src/edit/ops/objects.rs

The edits of objects: a new one, a change, and one that goes.

## ObjectChange

```rust
pub struct ObjectChange { pub name: Option<String>, pub of: Option<Of>, pub kind: Option<Kind>, pub at_ms: Option<u32>, skip_serializing_if = "Option::is_none", deserialize_with = "crate::edit::ops::arrangement::double_option" )] pub rect: Option<Option<[f32; 4]>>, pub points: Option<Vec<[f32; 3]>>, skip_serializing_if = "Option::is_none", deserialize_with = "crate::edit::ops::arrangement::double_option" )] pub say: Option<Option<String>>, pub round: Option<f32>, pub start_ms: Option<u32>, pub end_ms: Option<u32> }
```

The fields of a new object or of a change. What is missing stays as it is. `rect` and `say` can be `null` to take them away.

## next_object_id

```rust
pub fn next_object_id(doc: &EditDoc) -> String
```

The next free id, `o1` onwards. A removed id can come back only when it was the last one.

## changed

```rust
pub fn changed(o: Object, with: ObjectChange, all_ms: u32) -> Object
```

The object with the change laid over it, and everything in range. An empty name is not taken.

## apply_object

```rust
pub fn apply_object(doc: &mut EditDoc, op: EditOp)
```

A new object is there for the whole recording and is called "Object 2" until it gets a name. When one is removed, every effect that was for it works on everything again.
