# src-tauri/src/bridge/blender.rs

Blender: started without a window, with its own settings instead of the person's, and with its network switched off.

## Blender

```rust
pub struct Blender;
```

The program.

## newest

```rust
fn newest(home: &Path) -> Option<PathBuf>
```

The newest version in the folder where Blender installs itself.

## Blender::key

```rust
fn key(&self) -> &'static str
```

`blender`.

## Blender::name

```rust
fn name(&self) -> &'static str
```

The name for people.

## Blender::find

```rust
fn find(&self) -> Option<PathBuf>
```

The newest installed one, or the one from the shop of Windows.

## Blender::ending

```rust
fn ending(&self) -> &'static str
```

`py`.

## Blender::frame

```rust
fn frame(&self) -> &'static str
```

`frame.py`.

## Blender::refused

```rust
fn refused(&self) -> &'static str
```

Words that lead out of Blender: other programs, the network, the system, the person's settings and files.

## Blender::orders

```rust
fn orders(&self, program: &Path, folder: &Path) -> Vec<Command>
```

One order: Blender in the background with the frame.
