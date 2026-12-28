# src-tauri/src/platform/windows/desk/pane.rs

An open window from the outside.

## GONE

```rust
pub const GONE: &str = "The window is not there any more.";
```

Said when the window was closed.

## NO_PICTURE

```rust
const NO_PICTURE: &str = "There is no picture of this window.";
```

Said when a window gives no picture.

## SHARP

```rust
const SHARP: u32 = 2560;
```

The longer side of the picture for the model.

## Pane

```rust
pub struct Pane { pub window: HWND, pub pid: u32, pub platform: Arc<Platform> }
```

The window, its process and the way to its picture.

## owner

```rust
pub fn owner(w: HWND) -> u32
```

The process a window belongs to, 0 when it is gone.

## cut

```rust
fn cut(p: TargetPicture, [x, y, w, h]: [f32; 4]) -> TargetPicture
```

Cuts a part out of a picture.

## Pane::bounds

```rust
pub fn bounds(&self) -> Result<[f32; 4], String>
```

What the recorder films, from the capture port, so that both speak of the same box.

## Pane::program

```rust
pub fn program(&self) -> String
```

The file name of the program.

## Pane::title

```rust
pub fn title(&self) -> String
```

The title bar.

## Pane::front

```rust
pub fn front(&self) -> bool
```

Whether the program has the keys. Its own menus and dialogs count.

## Pane::ours

```rust
pub fn ours(&self, [x, y]: [f32; 2]) -> bool
```

Whether the top window at a place belongs to the program.

## Pane::picture

```rust
pub fn picture(&self, part: Option<[f32; 4]>) -> Result<View, String>
```

A picture as a jpeg in memory. It is never written down.
