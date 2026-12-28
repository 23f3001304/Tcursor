# src-tauri/src/objects/mod.rs

Where the shapes of a project's objects are kept.

## mark

```rust
pub fn mark(o: &Object) -> u64
```

A number for everything the shape depends on: the place, the points and the times. The name is not part of it. When one of these changes, the old film no longer fits and the shape is found again.

## file

```rust
pub fn file(paths: &ProjectPaths, o: &Object) -> PathBuf
```

The film of an object. It is made again when it is missing, so the folder can be deleted at any time.

## serve_stdio

```rust
pub fn serve_stdio()
```

What `tcursor finder` runs: the program that looks at pictures, on its input and output.

## answer

```rust
fn answer(models: &Path)
```

Takes the pipes for itself and answers with the real models. ONNX Runtime prints lines of its own in the middle of its work, for example about the version of Direct3D. On the output they would end up between the answers, so nothing else may reach it.
